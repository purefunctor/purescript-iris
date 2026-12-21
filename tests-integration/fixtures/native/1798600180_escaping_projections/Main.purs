module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data List a = Nil | Cons a (List a)

data Pair a b = Pair a b

split :: forall a. a -> List a -> Pair a (List a)
split fallback list = case list of
  Nil -> Pair fallback Nil
  Cons head tail -> Pair head tail

length :: forall a. List a -> Int
length Nil = 0
length (Cons _ tail) = 1 + length tail

main :: Effect Unit
main = do
  let list = Cons "a" (Cons "b" (Cons "c" Nil))
  case split "none" list of
    Pair head tail -> log (head <> " " <> show (length tail))
  case split "none" (Cons "x" Nil) of
    Pair head tail -> log (head <> " " <> show (length tail))
