module Main where

import Prelude

import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

type Item = { run :: Int -> Int, weight :: Int }

make :: Int -> (Item -> Int) -> Int
make seed use = go 24 0
  where
  self =
    { run: \value -> go value 0
    , first: { run: \value -> if value <= 0 then seed else self.run (value - 1), weight: 1 }
    , second: { run: \value -> if value <= 0 then seed else self.run (value - 1), weight: 2 }
    , third: { run: \value -> if value <= 0 then seed else self.run (value - 1), weight: 3 }
    , fourth: { run: \value -> if value <= 0 then seed else self.run (value - 1), weight: 4 }
    }

  go count total =
    if count <= 0 then total
    else if count `mod` 4 == 0 then go (count - 1) (total + use self.first)
    else if count `mod` 4 == 1 then go (count - 1) (total + use self.second)
    else if count `mod` 4 == 2 then go (count - 1) (total + use self.third)
    else go (count - 1) (total + use self.fourth)

main :: Effect Unit
main = do
  seed <- Ref.new 2 >>= Ref.read
  use <- Ref.new (\item -> item.weight) >>= Ref.read
  logShow (make seed use)
