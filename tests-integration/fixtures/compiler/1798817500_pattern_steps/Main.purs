-- @inline export count arity=1
module Main (nested, after, guarded, seeded, alias) where

import Prelude

import Data.Maybe (Maybe(..))
import Data.Tuple (Tuple(..))

data Stream = Stream (Int -> (Unit -> Int) -> (Int -> Int) -> Int)

count :: Stream -> Int -> Int
count (Stream step) =
  let
    loop i n = step i (\_ -> n) (\next -> loop next (n + 1))
  in loop 0

nested :: (Int -> Int) -> Int -> Int
nested next limit = count (Stream step) 0
  where
  step i done yield =
    let
      { bounds: Tuple end j, k } = { bounds: Tuple limit (next i), k: next (i + 1) }
    in if i >= end then done unit else yield (j + k - i - 2)

after :: (Int -> Int) -> Int -> Int
after next limit = nested next limit + 1

guarded :: (Int -> Int) -> Int -> Int
guarded next limit = count (Stream step) 0
  where
  step i done yield = case Tuple i (next i) of
    Tuple current n
      | current >= limit -> done unit
      | Just k <- Just n -> yield k
      | otherwise -> done unit

seeded :: Int -> Int -> Int
seeded limit = count (Stream \i done yield ->
  if i >= limit then done unit else yield (i + 1))

alias :: Int -> Int
alias limit =
  let less = (<)
  in count (Stream \i done yield -> if less i limit then yield (i + 1) else done unit) 0
