#!/bin/sh

set -u
set -o pipefail

wsm="./target/wasm32-wasip1/release-wasi/longs2ints.wasm"

help(){
  wazero run "${wsm}" -h 2>&1 |
    bat --language=help
}

ex1(){
  printf '%016x\n' \
    2 3 5 7 |
    xxd -r -ps |
    wazero run "${wsm}" -b -s |
    xxd
}

ex2(){
  printf '%016x\n' \
    2 3 5 7 |
    xxd -r -ps |
    wazero run "${wsm}" -l -s |
    xxd
}

ex3(){
  printf '%016x\n' \
    2 3 5 7 |
    xxd -r -ps |
    wazero run "${wsm}" -ib -ol -s |
    xxd
}

ex4(){
  printf '%s\n' \
    0000000000000000 \
    0000000000000001 \
    0000000000000002 \
    0000000076543210 \
    000000007f7f7f7f \
    000000007fffffff \
    0000000080000000 \
    0fffffffffffffff \
    8000000000000000 \
    ffffffffffffffff \
    f000000000000000 \
    0123456789abcdef |
    xxd -r -ps |
    wazero run "${wsm}" -b -s |
    xxd ||
    echo ng
}

ex5(){
  printf '%s\n' \
    0000000000000000 \
    0000000000000001 \
    0000000000000002 \
    0000000076543210 \
    000000007f7f7f7f \
    000000007fffffff \
    0000000080000000 \
    0fffffffffffffff \
    8000000000000000 \
    ffffffffffffffff \
    f000000000000000 \
    0123456789abcdef |
    xxd -r -ps |
    wazero run "${wsm}" -b -e |
    xxd || echo NG
}

#help

#ex1
#ex2
#ex3
#ex4
ex5
