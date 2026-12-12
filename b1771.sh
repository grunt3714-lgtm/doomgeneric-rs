set -e
cd /work
SEED=24990536263879465
echo "=== build port ==="
PORTBIN=$(python3 scripts/swarm/build.py port 2>/tmp/b1771.build.err) && echo "built: $PORTBIN" || { echo BUILD_FAILED; tail -30 /tmp/b1771.build.err; exit 1; }
echo "=== gen demo on lease seed ==="
rm -rf c1771 r1771 p1771
SWARM_SEED=$SEED SWARM_OUT=c1771 python3 scripts/swarm/gen.py demo
echo "cases=$(ls c1771/*.case | wc -l)"
head -8 "$(ls c1771/*.case | head -1)"
echo "=== ref state ==="
set +e
SWARM_CASES=c1771 SWARM_OUT=r1771 timeout 3000 python3 scripts/swarm/run.py ref state >/tmp/b1771.ref.log 2>&1
echo "REF_RC=$?"
tail -2 /tmp/b1771.ref.log
echo "=== port state ==="
SWARM_CASES=c1771 SWARM_OUT=p1771 timeout 3000 python3 scripts/swarm/run.py port state >/tmp/b1771.port.log 2>&1
echo "PORT_RC=$?"
tail -2 /tmp/b1771.port.log
set -e
echo "=== compare ==="
for f in r1771/*.out; do
  b=$(basename "$f")
  if cmp -s "$f" "p1771/$b"; then echo "OK $b"; else
    echo "DIFF $b: ref=$(wc -l < "$f") port=$(wc -l < "p1771/$b") lines"
    diff "$f" "p1771/$b" | head -4 || true
  fi
done
echo "=== first port case raw trace tail ==="
CASE="$(ls c1771/*.case | head -1)"
rm -rf /tmp/w1771; mkdir -p /tmp/w1771
port/target/release/doom-headless run "$CASE" /tmp/raw1771 /tmp/w1771 2>&1 | tail -3
echo "DIRECT_RC=$?"
echo "raw_lines=$(wc -l < /tmp/raw1771)"
tail -3 /tmp/raw1771
echo DONE