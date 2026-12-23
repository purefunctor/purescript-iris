module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data List a = Nil | Cons a (List a)

range :: Int -> Int -> List Int
range low high = go high Nil
  where
  go n result = if n < low then result else go (n - 1) (Cons n result)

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
  let unique = mapList (_ * 2) (range 1 3000)
  log (show (sumList unique))
  let shared = range 1 3000
  let doubled = mapList (_ * 2) shared
  let tripled = mapList (_ * 3) shared
  log (show (sumList doubled + sumList tripled + sumList shared))
