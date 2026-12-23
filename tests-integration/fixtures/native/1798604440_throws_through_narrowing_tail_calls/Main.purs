module Main where

import Prelude

import Data.Either (either)
import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (message, throw, try)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

narrow :: Int -> Int -> Int
narrow n m
  | n > m = unsafePerformEffect (throw ("narrow " <> show n))
  | otherwise = narrow (n + 1) m + narrow (n + 2) m

wide :: Int -> Int -> Int -> Int -> Int -> Int -> Int -> Int -> Int -> Int -> Int
wide a b c d e f g h i j
  | a <= 0 = narrow b (c + d + e + f + g + h + i + j)
  | otherwise = wide (a - 1) c d e f g h i j b + wide (a - 2) b c d e f g h i j

caller :: Int -> String
caller n = a <> b <> c <> d <> e <> f <> g <> h <> show value
  where
  a = show n
  b = show (n + 1)
  c = show (n + 2)
  d = show (n + 3)
  e = show (n + 4)
  f = show (n + 5)
  g = show (n + 6)
  h = show (n + 7)
  value = wide (n - 3) n 1 2 3 4 5 6 7 8

main :: Effect Unit
main = do
  ref <- Ref.new 3
  n <- Ref.read ref
  outcome <- try (Ref.new n >>= Ref.read >>= \m -> log (caller m))
  log (either message (const "ok") outcome)
