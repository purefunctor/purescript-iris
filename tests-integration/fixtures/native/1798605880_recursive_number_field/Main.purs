module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

foreign import makeNaN :: Int -> Number
foreign import payload :: Number -> Int

data Acc = Acc Int Number

loop :: Acc -> Int
loop (Acc 0 value) = payload value
loop (Acc n value) = loop (Acc (n - 1) value)

main :: Effect Unit
main = log (show (loop (Acc 1 (makeNaN 42))))
