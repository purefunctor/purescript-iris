-- @inline export stepArray(..).step always
-- @inline export stepInt.step never
module Steps where

import Prelude

import Type.Equality (class TypeEquals, from, to)

class Step a where
  step :: a -> Int -> a

instance stepArray :: TypeEquals a Int => Step (Array a) where
  step xs n = map (\x -> from (to x * 3 + n)) xs

instance stepInt :: Step Int where
  step x n = x * 3 + n

advance :: Int -> Int -> Int
advance = step

loop :: forall a. (a -> Int -> a) -> a -> Int -> a
loop f = go
  where
  go acc 0 = acc
  go acc n = go (f acc n) (n - 1)
