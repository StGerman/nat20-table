#!/bin/sh
# The party map's sheets (MAP-40), from the checkout: both sheets over the plain signs, every state, EN and RU.
# The fullest state of each sheet keeps the frozen layout in layouts/ (pass --freeze to lay it out afresh and
# rewrite layouts/); the others reuse it, so nothing moves between states. Output in out/ (ignored).
set -e
cd "$(dirname "$0")"
FREEZE=""; [ "$1" = "--freeze" ] && FREEZE="--freeze"
N="node --experimental-strip-types --no-warnings"
AD=snitt_yielded,asked_after_the_ridge_farm,left_col_in_the_stocks
RD=paid_the_toll,saw_the_company_board
$N working.ts wendford-area-turned 0.043 --signs --all >/dev/null
$N working.ts wendford-area-turned 0.043 --signs >/dev/null
$N working.ts wend-region 0.043 --signs >/dev/null
for L in en ru; do
  $N notes.ts wendford-area-turned 0.043 --all --signs $FREEZE --lang=$L --deeds=$AD >/dev/null
  $N notes.ts wendford-area-turned 0.043 --all --signs --lang=$L >/dev/null
  $N notes.ts wendford-area-turned 0.043 --signs --lang=$L >/dev/null
  $N notes.ts wend-region 0.043 --signs $FREEZE --lang=$L --deeds=$RD >/dev/null
  $N notes.ts wend-region 0.043 --signs --lang=$L >/dev/null
done
ls out/*-working-notes-signs*.png
