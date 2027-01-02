module Main where

import Prelude

import Partial.Unsafe (unsafeCrashWith)

crashing :: Int -> Int
crashing x = { kept: x, crash: unsafeCrashWith "discarded field" :: Int }.kept

computed :: Int -> Int
computed x = { kept: x, total: countdown 3 }.kept

recursive :: Int -> Int
recursive x = { kept: x, step: countdown }.kept

type Source = { run :: Int -> Int, other :: Int }

select :: Source -> Int -> Int
select source = { run: source.run, other: source.other }.run

invoke :: Source -> Int
invoke source = { run: source.run, other: source.other }.run 4

countdown :: Int -> Int
countdown n = if n <= 0 then 0 else countdown (n - 1)

strictCycle :: Boolean -> Int
strictCycle _ = value
  where
  value :: Int
  value = { first: value, second: 1 }.second
