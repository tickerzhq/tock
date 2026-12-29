import std/[os, strutils]
let n = paramStr(1).parseInt
var i = 0
while n == 0: i = (i + 1) mod 1000
echo n + 1
