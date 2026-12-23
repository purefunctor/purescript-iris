module Main where

import Prelude

import Data.Array as Array
import Data.Maybe (Maybe(..), fromMaybe)
import Effect (Effect)
import Effect.Console (log, logShow)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

type Counter = { step :: Int -> Int, limit :: Int, label :: String }

counter :: Ref.Ref (Array Int) -> Maybe Int -> Int -> Counter
counter shared extra seed = self
  where
  self =
    { step: \value ->
        if value >= self.limit then value + fromMaybe 0 extra + Array.length (unsafePerformEffect (Ref.read shared))
        else self.step (value + 1)
    , limit: fromMaybe 0 (Array.head (map (\value -> if value < 0 then self.limit else value) [ seed ]))
    , label: "constant"
    }

loop :: Ref.Ref (Array Int) -> Counter -> Int -> Int -> Int
loop shared kept count total =
  if count == 0 then total
  else loop shared kept (count - 1) ((total + (counter shared Nothing (count `mod` 7)).step 0 + kept.step 0) `mod` 100003)

main :: Effect Unit
main = do
  rounds <- Ref.new 700 >>= Ref.read
  shared <- Ref.new [ rounds, rounds + 1 ]
  let kept = counter shared (Just rounds) 3
  logShow (loop shared kept rounds 0)
  Ref.modify_ (Array.cons 1) shared
  logShow (kept.step 0)
  log kept.label
