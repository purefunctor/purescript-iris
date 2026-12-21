module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data List a = Nil | Cons a (List a)

data Wrap = Wrap (List Int)

build :: Int -> List Int -> List Int
build 0 acc = acc
build n acc = build (n - 1) (Cons n acc)

wrap :: Int -> Wrap
wrap n = Wrap (build n Nil)

total :: List Int -> Int
total = go 0
  where
  go acc Nil = acc
  go acc (Cons x xs) = go (acc + x) xs

weigh :: Wrap -> Int -> Int
weigh (Wrap items) x = total items + x

bump :: Int -> List Int
bump n = case wrap n of
  w@(Wrap (Cons x xs)) -> let k = weigh w x in Cons k xs
  Wrap _ -> Nil

main :: Effect Unit
main = do
  log (show (total (bump 3)))
  log (show (total (bump 4)))
