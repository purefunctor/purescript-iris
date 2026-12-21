module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data List a = Nil | Cons a (List a)

build :: forall a. a -> Int -> List a
build x 0 = Nil
build x n = Cons x (build x (n - 1))

lengthList :: forall a. List a -> Int
lengthList Nil = 0
lengthList (Cons _ rest) = 1 + lengthList rest

ignoreFirst :: forall a. a -> List a -> List a
ignoreFirst _ xs = xs

test :: String -> Int -> Int
test x n = case build x n of
  Cons h rest -> lengthList (ignoreFirst h rest)
  Nil -> 0

main :: Effect Unit
main = log (show (test "item" 5))
