-- @inline export checkInt.check never
-- @inline export checkInt.bump never
module Methods where

import Prelude

foreign import inspect :: Int -> Int

increment :: Int -> Int
increment x = x + 1

class Check a where
  check :: a -> Int
  bump :: a -> Int

instance checkInt :: Check Int where
  check = inspect
  bump = increment

inspectAlias :: Int -> Int
inspectAlias = check

incrementAlias :: Int -> Int
incrementAlias = bump
