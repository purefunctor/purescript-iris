module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data List a = Nil | Cons a (List a)

range :: Int -> Int -> List Int
range low high = if low > high then Nil else Cons low (range (low + 1) high)

mapList :: forall a b. (a -> b) -> List a -> List b
mapList _ Nil = Nil
mapList f (Cons head tail) = Cons (f head) (mapList f tail)

sumList :: List Int -> Int
sumList = go 0
  where
  go total Nil = total
  go total (Cons head tail) = go (total + head) tail

main :: Effect Unit
main = do
  let unique = mapList (_ * 2) (range 1 1000)
  log (show (sumList unique))
  let shared = range 1 100
  let doubled = mapList (_ * 2) shared
  let tripled = mapList (_ * 3) shared
  log (show (sumList doubled + sumList tripled + sumList shared))
