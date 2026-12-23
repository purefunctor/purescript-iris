module Main where

import Prelude

import Data.Array as Array
import Data.Foldable (foldl)
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

type Handlers =
  { next :: Int -> Int
  , handler0 :: Int -> Int
  , handler1 :: Int -> Int
  , handler2 :: Int -> Int
  , handler3 :: Int -> Int
  , handler4 :: Int -> Int
  , handler5 :: Int -> Int
  , handler6 :: Int -> Int
  , handler7 :: Int -> Int
  , handler8 :: Int -> Int
  , handler9 :: Int -> Int
  , handler10 :: Int -> Int
  , handler11 :: Int -> Int
  , handler12 :: Int -> Int
  , handler13 :: Int -> Int
  , handler14 :: Int -> Int
  , handler15 :: Int -> Int
  }

guard :: Int -> (Int -> Int) -> Int -> Int
guard limit handler = \value -> if value > limit then handler value else value

handlers :: Int -> Handlers
handlers seed = self
  where
  self =
    { next: \count -> if count <= 0 then self.handler0 seed else self.next (count - 1)
    , handler0: guard 0 (\value -> value + seed)
    , handler1: guard 1 (\value -> value + seed)
    , handler2: guard 2 (\value -> value + seed)
    , handler3: guard 3 (\value -> value + seed)
    , handler4: guard 4 (\value -> value + seed)
    , handler5: guard 5 (\value -> value + seed)
    , handler6: guard 6 (\value -> value + seed)
    , handler7: guard 7 (\value -> value + seed)
    , handler8: guard 8 (\value -> value + seed)
    , handler9: guard 9 (\value -> value + seed)
    , handler10: guard 10 (\value -> value + seed)
    , handler11: guard 11 (\value -> value + seed)
    , handler12: guard 12 (\value -> value + seed)
    , handler13: guard 13 (\value -> value + seed)
    , handler14: guard 14 (\value -> value + seed)
    , handler15: guard 15 (\value -> value + seed)
    }

main :: Effect Unit
main = do
  seed <- Ref.new 2 >>= Ref.read
  logShow (foldl (\total index -> total + (handlers (seed + index)).next 3) 0 (Array.range 1 50))
