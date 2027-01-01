#!/usr/bin/env bash
# Drive the built app as a user would and keep what it showed.
#   verify.sh doctor     is this checkout worth driving?
#   verify.sh run        every mapped feature, with evidence
set -euo pipefail

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)
app=$repo/target/release/mbox-cleaner
sample=$repo/tests/fixtures/sample.mbox

doctor() {
    for tool in cargo tmux python3; do
        command -v "$tool" >/dev/null || { echo "missing: $tool"; return 1; }
    done
    [ -f "$sample" ] || { echo "missing: $sample"; return 1; }
    [ -x "$app" ] || { echo "not built: cargo build --release"; return 1; }
    if [ -n "$(find "$repo/src" "$repo/Cargo.toml" -newer "$app" -print -quit)" ]; then
        echo "stale build: cargo build --release"
        return 1
    fi
    echo "ok: $app at $(git -C "$repo" rev-parse --short HEAD)"
}

if [ "${1:-}" = doctor ]; then doctor; exit; fi
[ "${1:-}" = run ] || { echo "usage: verify.sh doctor|run" >&2; exit 2; }

(cd "$repo" && cargo build --release --quiet)
doctor

run=$(date +%Y%m%d-%H%M%S)-$$
evidence=$repo/target/verify/$run
work=$(mktemp -d)
socket=verify-$run
mkdir -p "$evidence"
# Only what this run started is torn down; the evidence stays.
trap 'tmux -L "$socket" kill-server 2>/dev/null || true; rm -rf "$work"' EXIT
cp "$sample" "$work/sample.mbox"
cd "$work"

fail() { echo "FAIL  $1" | tee -a "$evidence/result.txt"; exit 1; }
pass() { echo "PASS  $1" | tee -a "$evidence/result.txt"; }
has() { grep -qF -- "$2" "$1" || fail "$3 (no '$2' in $(basename "$1"))"; }
lacks() { ! grep -qF -- "$2" "$1" || fail "$3 ('$2' is in $(basename "$1"))"; }

# Run one command and record it with its output and exit code.
cli() {
    local name=$1 code=0
    shift
    "$app" "$@" >out 2>&1 || code=$?
    { echo "\$ mbox-cleaner $*"; tr '\r' '\n' <out; echo "exit: $code"; } >"$evidence/$name.txt"
}

screen() { tmux -L "$socket" capture-pane -p -t app; }
press() { tmux -L "$socket" send-keys -t app "$@"; }
see() {
    for _ in $(seq 100); do
        if screen | grep -qF -- "$1"; then return; fi
        sleep 0.1
    done
    screen >"$evidence/failed-screen.txt"
    fail "screen never showed '$1'"
}
shot() { screen >"$evidence/$1.txt"; }

# import-and-report
cli 01-import import sample.mbox
has "$evidence/01-import.txt" "Imported 4 messages" "import"
has "$evidence/01-import.txt" "exit: 0" "import"
cli 02-report report
has "$evidence/02-report.txt" "4 messages" "report"
has "$evidence/02-report.txt" "news@shop.example" "report"
pass "import-and-report"

# mark-and-export, protected-mail
tmux -L "$socket" -f /dev/null new-session -d -s app -x 100 -y 20 "$app tui"
see "Newsletters and mailing lists"
shot 03-suggestions
press 2
see "news@shop.example"
press Space
see "Marked: 2 messages"
shot 04-sender-marked
press Enter
see "Your receipt"
shot 05-inside-sender
grep -F "Your receipt" "$evidence/05-inside-sender.txt" | grep -qF "[ ]" || fail "starred mail was marked"
press BSpace
see "Messages Group"
press e
see "Exported 2 messages"
shot 06-exported
press q
cp marked.csv "$evidence/marked.csv"
cp gmail-queries.txt "$evidence/gmail-queries.txt"
has "$evidence/marked.csv" "Weekend deals" "export"
# Both marked messages, and nothing else.
python3 -I -c 'import csv,sys
rows = csv.DictReader(open(sys.argv[1], newline="", encoding="utf-8"))
sys.exit(sorted(r["message_id"] for r in rows) != ["1@t", "2@t"])' "$evidence/marked.csv" || fail "marked.csv does not list both marked messages"
lacks "$evidence/marked.csv" "Your receipt" "protected-mail"
[ "$(cat "$evidence/gmail-queries.txt")" = \
    "from:news@shop.example -is:starred -is:important before:2019/01/02" ] || fail "unexpected search"
python3 -I - "$work/mail.db" >"$evidence/07-database.txt" <<'PY'
import sqlite3, sys
db = sqlite3.connect(f"file:{sys.argv[1]}?mode=ro", uri=True)
for row in db.execute("SELECT marked, labels, subject FROM messages ORDER BY id"):
    print("marked" if row[0] else "kept  ", "|", row[1], "|", row[2])
PY
[ "$(grep -c '^marked' "$evidence/07-database.txt")" = 2 ] || fail "database marks"
pass "mark-and-export"
pass "protected-mail"

# translated-labels: made-up Portuguese-style mail
printf 'From a Tue Jan 01 00:00:00 2019\nX-Gmail-Labels: Spam,Important,Com estrela\nSubject: ola\n\nhola\n' >pt.mbox
cli 08-translated-labels import pt.mbox pt.db
has "$evidence/08-translated-labels.txt" "NOT protected" "translated-labels"
pass "translated-labels"

# errors
echo "not mail" >notes.txt
cli 09-not-mail import notes.txt other.db
has "$evidence/09-not-mail.txt" "is this an mbox file" "errors"
has "$evidence/09-not-mail.txt" "exit: 1" "errors"
cli 10-missing-db report absent.db
has "$evidence/10-missing-db.txt" "not found" "errors"
has "$evidence/10-missing-db.txt" "exit: 1" "errors"
pass "errors"

echo "evidence: ${evidence#"$repo"/}"
