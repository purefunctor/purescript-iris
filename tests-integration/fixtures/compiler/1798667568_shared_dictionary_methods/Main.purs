-- @inline export adjustInt(..).increase arity=1
-- @inline export adjustInt(..).decrease always
-- @inline export increment never
-- @inline export decrement never
-- @inline Steps.stepInt.step always
module Main where

import Prelude

import Data.Function.Uncurried (mkFn2, runFn2)
import Steps (advance, loop, step)
import Type.Equality (class TypeEquals, to)

increment :: Int -> Int
increment n = n + 1

decrement :: Int -> Int
decrement n = n - 1

class Adjust a where
  increase :: a -> Int
  decrease :: a -> Int

instance adjustInt :: TypeEquals a Int => Adjust a where
  increase = increment <<< to
  decrease = decrement <<< to

up :: Int -> Int
up = increase

down :: Int -> Int
down = decrease

applyUp :: Int -> Int
applyUp n = up n

applyDown :: Int -> Int
applyDown n = down n

advanceTwice :: Int -> Int
advanceTwice x = advance (advance x 1) 2

repeated :: forall a. TypeEquals a Int => Array a -> Int -> Array a
repeated xs n = loop step xs n

once :: forall a. TypeEquals a Int => Array a -> Array a
once xs = runFn2 (mkFn2 step) xs 3
