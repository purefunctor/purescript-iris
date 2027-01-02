-- @inline export outer never
module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data List a = Nil | Cons a (List a)

data Mid = Mid (List Int)

data Outer = Outer Mid

build :: Int -> List Int -> List Int
build 0 acc = acc
build n acc = build (n - 1) (Cons n acc)

outer :: Int -> Outer
outer n = Outer (Mid (build n Nil))

total :: List Int -> Int -> Int
total Nil acc = acc
total (Cons x xs) acc = total xs (acc + x)

outerWeight :: Outer -> Int
outerWeight (Outer (Mid items)) = total items 0

midWeight :: Mid -> Int
midWeight (Mid items) = total items 1

measure :: Boolean -> Int -> Int
measure flag n =
  let whole = outer n
  in case whole of
    Outer mid -> case mid of
      Mid items ->
        let first = outerWeight whole
            bias = if flag then 1 else 2
        in bias + first + total items 0 + midWeight mid

divide :: Int -> Int -> Int
divide x y = x / y

modulo :: Int -> Int -> Int
modulo x y = x `mod` y

main :: Effect Unit
main = do
  log (show (measure true 50))
  log (show (measure false 60))
  let seven = measure true 2 - 1
  log (show (divide seven 2 + divide (-seven) 2 + divide seven (-2) + divide seven 0))
  log (show (modulo seven 2 + modulo (-seven) 2 + modulo seven (-2) + modulo seven 0))
