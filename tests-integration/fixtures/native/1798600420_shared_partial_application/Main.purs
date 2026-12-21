module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data List a = Nil | Cons a (List a)

mapList :: forall a b. (a -> b) -> List a -> List b
mapList _ Nil = Nil
mapList f (Cons head tail) = Cons (f head) (mapList f tail)

sumList :: List Int -> Int
sumList Nil = 0
sumList (Cons head tail) = head + sumList tail

scale :: String -> Int -> Int -> Int
scale label factor value = if label == "" then value else factor * value

applyTwice :: (Int -> Int) -> List Int -> List Int
applyTwice function list = mapList function (mapList function list)

applyEach :: List (Int -> Int) -> Int -> Int
applyEach Nil value = value
applyEach (Cons function rest) value = applyEach rest (function value)

main :: Effect Unit
main = do
  let label = "scaled"
  let list = Cons 1 (Cons 2 (Cons 3 Nil))
  let scaler = scale label 3
  log (show (sumList (applyTwice scaler list)))
  let total = sumList list
  let shared = scale (show total) total
  let functions = Cons shared (Cons shared (Cons (scale "" total) Nil))
  log (show (applyEach functions 5))
