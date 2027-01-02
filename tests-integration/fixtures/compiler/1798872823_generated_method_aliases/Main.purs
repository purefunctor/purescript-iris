module Main (choose, twice) where

import Prelude

class Pick a where
  pick :: a -> a -> a

instance pickBoolean :: Pick Boolean where
  pick = first

first :: Boolean -> Boolean -> Boolean
first a _ = a

choose :: Boolean -> Boolean
choose b = if b then pick true false else pick false true

instance pickInt :: Pick Int where
  pick = larger

larger :: Int -> Int -> Int
larger a b = if a > b then a else b

twice :: Int -> Int
twice x = pick (pick x 1) (pick 2 x)
