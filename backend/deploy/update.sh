#!/usr/bin/env bash
set -Eeuo pipefail
umask 022
state="$HOME/.local/share/map-deploy"
site=/var/www/map
bin="$site/backend/target/release/backend"
web="$site/frontend"
export GIT_TERMINAL_PROMPT=0
export PATH="$HOME/.cargo/bin:$PATH"
cd "$state"
exec 9>update.lock
flock -n 9 || exit 0

if [[ ! -d repo/.git ]]; then
  git clone --single-branch --branch main https://github.com/Summerburier/hangzhou-nightlight-map.git repo
fi
cd repo
timeout 90 git fetch -q origin refs/heads/main:refs/remotes/origin/main
next=$(git rev-parse origin/main)
old=$(cat "$state/deployed" 2>/dev/null || true)
[[ "$old" != "$next" || ${1:-} == --force ]] || exit 0
echo "Checking release $next"
front=1
back=1
if [[ -n "$old" && ${1:-} != --force ]]; then
  git merge-base --is-ancestor "$old" "$next" || { echo 'Non-fast-forward update; review before using --force'; exit 1; }
  git diff --quiet "$old" "$next" -- frontend ':(exclude)frontend/*.md' && front=0
  git diff --quiet "$old" "$next" -- backend/src backend/migrations backend/Cargo.toml backend/Cargo.lock backend/build.rs && back=0
  [[ ${1:-} != --frontend ]] || front=1
fi
git checkout -q --detach "$next"
if (( front )); then
  test -s "$state/frontend.env"
  if [[ -s "$HOME/.nvm/nvm.sh" ]]; then
    source "$HOME/.nvm/nvm.sh" --no-use
    nvm use --silent default
  fi
  (
    cd frontend
    install -m 600 "$state/frontend.env" .env.local
    npm ci --no-audit --no-fund --prefer-offline --fetch-retries=2
    node_modules/.bin/vite build
    test -s dist/index.html
  )
fi
if (( back )); then
  # Build outside the live directory. SQLx embeds migrations at compile time.
  touch backend/src/main.rs
  cargo build --manifest-path backend/Cargo.toml --release --locked -j 1
  test -x backend/target/release/backend
fi

healthy() {
  for ((i=0; i<20; i++)); do
    if curl -fsS --max-time 5 http://127.0.0.1:3000/api/v1/catalog -o /dev/null; then return 0; fi
    sleep 2
  done
  return 1
}
restart() { sudo -n systemctl restart map-backend.service; }
switched=0
published=0
rollback() {
  rc=$?
  trap - EXIT
  set +e
  if (( published )); then
    install -m 644 "$state/previous.html" "$web/.index-next" && mv -f "$web/.index-next" "$web/index.html"
  fi
  if (( switched )); then
    install -m 755 "$state/previous-backend" "$bin.next" && mv -f "$bin.next" "$bin" && restart
  fi
  echo "Deployment failed for $next; check service logs" >&2
  exit "$rc"
}
trap rollback EXIT
trap 'exit 1' TERM INT
if (( back )); then
  cp "$bin" "$state/previous-backend"
  install -m 755 backend/target/release/backend "$bin.next"
  switched=1
  mv -f "$bin.next" "$bin"
  restart
  healthy
fi
if (( front )); then
  cp "$web/index.html" "$state/previous.html"
  # Old hashed assets remain available to browsers with the previous HTML.
  tar -C frontend/dist --exclude=./index.html --mode='u+rwX,go+rX' -cf - . | tar -C "$web" --no-overwrite-dir -xf -
  install -m 644 frontend/dist/index.html "$web/.index-next"
  published=1
  mv -f "$web/.index-next" "$web/index.html"
  cmp frontend/dist/index.html "$web/index.html"
  healthy
fi
printf '%s\n' "$next" > "$state/deployed.next"
mv -f "$state/deployed.next" "$state/deployed"
trap - EXIT
echo "Deployed $next frontend=$front backend=$back"
