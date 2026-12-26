module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Acc = Acc Int Int

loop :: Acc -> Acc
loop acc@(Acc n total) =
  if n == 0 then acc
  else loop (Acc (n - 1) (total + n))

main :: Effect Unit
main = case loop (Acc 3 7) of
  Acc _ total -> log (show total)
