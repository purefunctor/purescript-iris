module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data List a = Nil | Cons a (List a)

append :: forall a. List a -> List a -> List a
append Nil right = right
append (Cons head tail) right = Cons head (append tail right)

length :: forall a. List a -> Int
length Nil = 0
length (Cons _ tail) = 1 + length tail

main :: Effect Unit
main = do
  let list = Cons 1 (Cons 2 (Cons 3 Nil))
  let doubled = append list list
  log (show (length doubled))
  log (show (length (append doubled doubled)))
