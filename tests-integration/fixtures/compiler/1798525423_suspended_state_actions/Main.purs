module Main where

import Prelude

import Data.Function.Uncurried (Fn2, runFn2)
import Data.Tuple (Tuple(..))
import Library (State, suspend)

read :: State
read = suspend \s -> Tuple s s

advance :: (Int -> Int) -> State
advance f = suspend \s -> Tuple s (f s)

resumeWith :: { callback :: Fn2 Int Int Int } -> Int
resumeWith r = case Tuple r.callback 5 of
  Tuple callback state -> runFn2 callback state state
