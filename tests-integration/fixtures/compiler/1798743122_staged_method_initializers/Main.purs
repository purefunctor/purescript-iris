module Main where

import Prelude

import Data.Bifunctor (bimap)
import Data.Tuple (Tuple)

foreign import observe :: Int -> Int

class Prepare a where
  prepare :: Int -> Int -> a -> Int

instance Prepare Int where
  prepare a b = let value = observe (a + b) in \c -> value - c

class Ready a where
  ready :: a -> Int

instance Prepare a => Ready a where
  ready = prepare 5 6

adjust :: Tuple Int Int -> Tuple Int Int
adjust = bimap (_ + 1) (_ - 2)

strict :: Int -> Int
strict = prepare 3 4

forwarded :: Int -> Int
forwarded = ready
