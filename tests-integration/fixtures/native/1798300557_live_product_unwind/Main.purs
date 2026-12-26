module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (catchException, message, throw)
import Effect.Ref as Ref

data Pair = Pair String String

make :: Int -> Pair
make n = Pair ("first " <> show n) ("second " <> show n)

check :: Int -> Effect Int
check n = if n > 5 then throw ("rejected " <> show n) else pure n

main :: Effect Unit
main = catchException (log <<< message) do
  source <- Ref.new 7
  n <- Ref.read source
  let pair = make n
  k <- check n
  case pair of
    Pair first second -> log (first <> second <> show k)
