module Main where

import Prelude

import Data.Int.Bits (complement)
import Effect (Effect)
import Effect.Ref (Ref)
import Effect.Ref as Ref
import Effect.Uncurried (EffectFn1, EffectFn2, mkEffectFn2, runEffectFn1, runEffectFn2)

addToReference :: EffectFn2 (Ref Int) Int Int
addToReference = mkEffectFn2 \reference amount -> Ref.modify (_ + amount) reference

add :: Ref Int -> Int -> Effect Int
add = runEffectFn2 addToReference

addTwice :: Ref Int -> Effect Int
addTwice reference = do
  _ <- add reference 2
  add reference 3

increment :: (Int -> Int) -> Ref Int -> Effect Unit
increment amount reference = void (add reference (amount 1))

addFive :: EffectFn2 (Ref Int) Int Int -> Ref Int -> Effect Int
addFive function reference = runEffectFn2 function reference 5

logTwice :: EffectFn1 String Unit -> String -> Effect Unit
logTwice log message = do
  runEffectFn1 log message
  runEffectFn1 log (message <> "!")

addTo :: Ref Int -> Int -> Effect Int
addTo reference = runEffectFn2 addToReference reference

inverted :: Ref Int -> (Int -> Int) -> Effect Int
inverted reference amount = complement <$> addTo reference (amount 3)
