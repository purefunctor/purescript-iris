module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

import Effect.Ref as Ref

data List a = Nil | Cons a (List a)

total :: List Int -> Int
total Nil = 0
total (Cons x xs) = x + total xs

main :: Effect Unit
main = do
  counter <- Ref.new 0
  next <- Ref.modify (_ + 10) counter
  log (show next)
  cell <- Ref.new (Cons 1 Nil)
  grown <- Ref.modify (Cons 2) cell
  log (show (total grown))
