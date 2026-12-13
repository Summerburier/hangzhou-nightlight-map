import type ImageTile from 'ol/ImageTile'
import type Tile from 'ol/Tile'

interface QueuedTileTask {
  priority: number
  seq: number
  img: HTMLImageElement
  src: string
}

const MAX_CONCURRENT = 6
const queue: QueuedTileTask[] = []
let activeCount = 0
let seqCounter = 0

function pumpQueue() {
  while (activeCount < MAX_CONCURRENT && queue.length > 0) {
    queue.sort((a, b) => a.priority - b.priority || a.seq - b.seq)
    const next = queue.shift()
    if (!next) break
    activeCount++

    const done = () => {
      next.img.removeEventListener('load', done)
      next.img.removeEventListener('error', done)
      activeCount = Math.max(0, activeCount - 1)
      pumpQueue()
    }

    next.img.addEventListener('load', done)
    next.img.addEventListener('error', done)
    next.img.src = next.src
  }
}

/**
 * 为 OpenLayers XYZ 图层生成带优先级并发控制的 tileLoadFunction：
 * priority=0 用于主夜光层，priority=1 用于生态/叠置辅助层，
 * 确保 3 Mbps 低带宽条件下优先完成主视图瓦片下载。
 */
export function createPrioritizedTileLoadFunction(priority: number) {
  return (tile: Tile, src: string) => {
    const imgTile = tile as ImageTile
    const img = imgTile.getImage() as HTMLImageElement
    queue.push({
      priority,
      seq: seqCounter++,
      img,
      src,
    })
    pumpQueue()
  }
}
