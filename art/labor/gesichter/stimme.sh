#!/bin/sh
# Die Sätze des Mönchs mit der eigenen Stimme sprechen: games/labor/speech/gesichter_*.wav
cd "$(dirname "$0")/../../.." || exit 1
sag() {
    ./target/release/skald --game labor voice "$2" --name "gesichter_$1" \
        --pitch 88 --size 0.95 --speed 0.86 --breath 0.4 --rough 0.45 --tune 0.85
}
sag 1 "They say the mountain sleeps. It does not sleep. It listens."
sag 2 "I was a boy when it called my brother by his name. He went up to answer."
sag 3 "Sixty winters I have kept this fire, so that someone is awake when he comes home."
sag 1_de "Man sagt, der Berg schläft. Er schläft nicht. Er hört zu."
