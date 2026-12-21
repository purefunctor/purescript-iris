module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data List a = Nil | Cons a (List a)

data Wrap = Wrap (List Int) | Sum Int

build :: Int -> List Int -> List Int
build 0 acc = acc
build n acc = build (n - 1) (Cons n acc)

wrap :: Int -> Wrap
wrap n = Wrap (build n Nil)

size :: List Int -> Int -> Int
size Nil acc = acc
size (Cons x xs) acc = size xs (acc + x)

merge :: Wrap -> List Int -> Wrap
merge (Wrap items) extra = Sum (size items 0 + size extra 0)
merge other _ = other

unwrap :: Wrap -> Int
unwrap (Sum value) = value
unwrap (Wrap items) = 1 + size items 0

combine :: Wrap -> Int
combine wrapped = case wrapped of
  Wrap items -> unwrap (merge wrapped items)
  other -> unwrap other

run :: Int -> Int
run n = combine (wrap n)

main :: Effect Unit
main = do
  log (show (run 100))
  log (show (run 5))
