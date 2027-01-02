module Main (choose, first, second) where

import Partial.Unsafe (unsafeCrashWith)

class Step a where
  step :: a -> a

first :: Boolean
first = unsafeCrashWith "first"

instance stepBoolean :: Step Boolean where
  step = toggle

toggle :: Boolean -> Boolean
toggle b = if b then second else false

second :: Boolean
second = unsafeCrashWith "second"

choose :: Boolean -> Boolean
choose x = if x then step true else step false
