module Main where

import Prelude

loops :: Int
loops =
  let
    one = loopsStep 0
    loopOne n = if n == 0 then one else loopOne (n - 1)
    two = loopsStep 1
    loopTwo n = if n == 0 then two else loopTwo (n - 1)
  in
    loopOne 1 + loopTwo 1

loopsStep :: Int -> Int
loopsStep = \n -> if n == 0 then loops else n

records :: Int
records =
  let
    first = { run: \n -> if n == 0 then first.seed else n, seed: recordsStep 0 }
    second = { run: \n -> if n == 0 then second.seed else n, seed: recordsStep 1 }
  in
    first.run 0 + second.run 0

recordsStep :: Int -> Int
recordsStep = \n -> if n == 0 then records else n

levels :: Int
levels =
  let
    outer =
      let
        one = levelsStep 0
        loopOne n = if n <= 0 then one else loopOne (n - 1)
        two = delayed 0
        loopTwo n = if n <= 0 then two else loopTwo (n - 1)
      in
        loopOne 1 + loopTwo 1
    delayed = \n -> if n == 0 then outer else n
  in
    outer

levelsStep :: Int -> Int
levelsStep = \n -> if n == 0 then levels else n
