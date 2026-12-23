module Main where

import Prelude

import Partial.Unsafe (unsafeCrashWith)

crashing :: Int -> Int
crashing x = { kept: x, crash: unsafeCrashWith "discarded field" :: Int }.kept

computed :: Int -> Int
computed x = { kept: x, total: countdown 3 }.kept

recursive :: Int -> Int
recursive x = { kept: x, step: countdown }.kept

countdown :: Int -> Int
countdown n = if n <= 0 then 0 else countdown (n - 1)

strictCycle :: Boolean -> Int
strictCycle _ = value
  where
  value :: Int
  value = { first: force \_ -> value, second: 1 }.second

force :: (Boolean -> Int) -> Int
force thunk = thunk true
