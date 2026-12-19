"""杭州发布包区县统计。依赖 numpy、rasterio、pymysql。默认只核算，加 --apply 写入。"""
import argparse
from collections import Counter
import json
import math
import os
from pathlib import Path
import ssl
from urllib.parse import parse_qs, unquote, urlsplit

import numpy as np
import pymysql
from rasterio.features import bounds, rasterize
from rasterio.io import MemoryFile

ROOT = Path(__file__).resolve().parents[1]
CITY = '330100'


def require(condition, message):
    if not condition:
        raise ValueError(message)


def connect(target):
    config = {}
    path = ROOT / '.env.local'
    if path.exists():
        for line in path.read_text(encoding='utf-8-sig').splitlines():
            key, sep, value = line.partition('=')
            if sep and not key.startswith('#'):
                config[key.strip()] = value.strip().strip('"').strip("'")
    config.update(os.environ)
    url = urlsplit(config['LOCAL_DATABASE_URL' if target == 'local' else 'DATABASE_URL'])
    tls = None
    if target == 'remote':
        ca = parse_qs(url.query).get('ssl-ca', ['atlas-ca.pem'])[0]
        tls = ssl.create_default_context(cafile=str(ROOT / ca))
    else:
        require(url.hostname in ('127.0.0.1', 'localhost', '::1'), '本地连接必须指向本机')
    return pymysql.connect(host=url.hostname, port=url.port or 3306, user=unquote(url.username),
                           password=unquote(url.password), database=url.path[1:], ssl=tls,
                           charset='utf8mb4', connect_timeout=10, autocommit=False)


def calculate(cur, version, pairs):
    def asset(name):
        cur.execute('SELECT content FROM map_assets WHERE version=%s AND filename=%s', (version, name))
        row = cur.fetchone()
        require(row, f'缺少 {name}')
        return row[0]

    def raster(name, bands):
        with MemoryFile(asset('raw-' + name)) as mem, mem.open() as ds:
            require(ds.count == bands and ds.crs.to_epsg() == 4326 and ds.nodata == -9999, name)
            return ds.read(), ds.transform

    cover, grid = raster('worldcover_ecology_fractions_2021.tif', 5)
    shape = cover.shape[1:]
    eco = cover.sum(axis=0) >= 0.5
    features = json.loads(asset('hangzhou_datav_districts_reference.geojson'))['features']
    regions, shapes, names = [], [], {}
    for feature in features:
        prop = feature['properties']
        code = str(prop['adcode'])
        names[prop['name']] = code
        shapes.append((feature['geometry'], int(code)))
        x0, y0, x1, y1 = bounds(feature['geometry'])
        zoom = max(9, min(12, math.floor(math.log2(360 / max(x1-x0, (y1-y0)*1.16)))))
        regions.append(dict(id=code, name=prop['name'], center=[(x0+x1)/2, (y0+y1)/2], zoom=zoom))
    require(len(set(names.values())) == len(features) == 13, '区县代码不完整')
    # 发布栅格按原始 DataV 边界裁切。统计采用相同像元中心规则，不用显示端偏移后的边界。
    zones = rasterize(shapes, out_shape=shape, transform=grid)
    masks = {r['id']: zones == int(r['id']) for r in regions}
    require(all(mask.any() for mask in masks.values()), '存在空区县')
    # 与全市统计一致，按每行南北纬度计算球面像元面积（平方千米）。
    lat = np.deg2rad(grid.f + grid.e * np.arange(shape[0]+1))
    area = np.broadcast_to(6371.0088**2 * abs(math.radians(grid.a)) * abs(np.diff(np.sin(lat)))[:, None], shape)
    cur.execute('SELECT pair,region_name FROM candidates WHERE version=%s', (version,))
    counts = Counter()
    for pair, name in cur.fetchall():
        # 跨区备注按候选点登记的主区县计一次。
        counts[pair, names[name.split('（')[0]]] += 1
    cur.execute('SELECT pair,valid_area_km2,mean_radiance_change,brightened_ecological_area_km2,'
                'candidate_count FROM regional_stats WHERE version=%s AND region_id=%s', (version, CITY))
    city = {row[0]: row[1:] for row in cur.fetchall()}
    require(len(city) == len(pairs) == 12 and set(city) == {p['id'] for p in pairs}, '全市统计时段不完整')
    rows = []
    for p in pairs:
        pair = p['id']
        data, transform = raster(f"viirs_diff_{p['toYear']}_minus_{p['fromYear']}.tif", 1)
        delta = data[0]
        valid = (delta != -9999) & np.isfinite(delta)
        require(grid == transform and np.array_equal(valid, zones != 0), f'{pair} 分区与有效像元不一致')
        bright = eco & (delta >= 0.5)
        batch = [(version, pair, code, float(area[mask].sum()), float(delta[mask].mean(dtype=np.float64)),
                  float(area[mask & bright].sum()), counts[pair, code]) for code, mask in masks.items()]
        totals = [sum(r[3] for r in batch), sum(r[4]*masks[r[2]].sum() for r in batch)/valid.sum(),
                  sum(r[5] for r in batch), sum(r[6] for r in batch)]
        require(np.allclose(totals, city[pair], rtol=0, atol=[1e-5, 1e-6, 1e-5, 0]),
                f'{pair} 与全市基准不符 {totals} / {city[pair]}')
        rows.extend(batch)
    print(f'{version} · {len(regions)} 区县 · {len(rows)} 条 · {np.count_nonzero(zones)} 个像元，全市核对通过')
    return sorted(regions, key=lambda r: r['id']), rows


def run(cur, apply):
    cur.execute('SELECT version,regions_json,pairs_json FROM dataset_releases WHERE is_current=1')
    version, previous, pairs = cur.fetchone()
    require(version == 'hz-20261211', '仅适用杭州 20261211 发布包')
    regions, rows = calculate(cur, version, json.loads(pairs))
    catalog = {r['id']: r for r in json.loads(previous)}
    require(CITY in catalog, '缺少杭州市目录')
    for region in regions:
        catalog.setdefault(region['id'], region)
    if not apply:
        return
    cur.execute('SELECT regions_json FROM dataset_releases WHERE version=%s AND is_current=1 FOR UPDATE', (version,))
    require(cur.fetchone() == (previous,), '发布目录已变动')
    cur.executemany('INSERT INTO regional_stats (version,pair,region_id,valid_area_km2,mean_radiance_change,'
                    'brightened_ecological_area_km2,candidate_count) VALUES (%s,%s,%s,%s,%s,%s,%s) '
                    'ON DUPLICATE KEY UPDATE valid_area_km2=VALUES(valid_area_km2),'
                    'mean_radiance_change=VALUES(mean_radiance_change),'
                    'brightened_ecological_area_km2=VALUES(brightened_ecological_area_km2),'
                    'candidate_count=VALUES(candidate_count)', rows)
    cur.execute('UPDATE dataset_releases SET regions_json=%s WHERE version=%s',
                (json.dumps(list(catalog.values()), ensure_ascii=False), version))
    cur.execute('SELECT pair,region_id,valid_area_km2,mean_radiance_change,brightened_ecological_area_km2,'
                'candidate_count FROM regional_stats WHERE version=%s', (version,))
    stored = {(r[0], r[1]): r[2:] for r in cur.fetchall()}
    require(all(stored.get(r[1:3]) == r[3:] for r in rows), '写入复核失败')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('target', choices=['local', 'remote'])
    parser.add_argument('--apply', action='store_true')
    args = parser.parse_args()
    with connect(args.target) as db:
        with db.cursor() as cursor:
            run(cursor, args.apply)
        if args.apply:
            db.commit()
            print('已提交区县统计与目录')
