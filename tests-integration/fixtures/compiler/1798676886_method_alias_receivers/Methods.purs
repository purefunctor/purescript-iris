-- @inline export checkInt.check never
-- @inline export checkInt.bump never
-- @inline export checkInt.hidden never
-- @inline export checkInt.external never
-- @inline export ordinaryAlias never
module Methods
  ( class Check
  , check
  , bump
  , hidden
  , external
  , inspect
  , inspectAlias
  , incrementAlias
  , hiddenAlias
  , externalAlias
  , ordinaryAlias
  , increment
  , withOps
  , select
  , pass
  ) where

import Prelude

import Other as Other

foreign import inspect :: Int -> Int
foreign import privateInspect :: Int -> Int

increment :: Int -> Int
increment x = x + 1

class Check a where
  check :: a -> Int
  bump :: a -> Int
  hidden :: a -> Int
  external :: a -> Int

instance checkInt :: Check Int where
  check = inspect
  bump = increment
  hidden = privateInspect
  external = Other.inspect

inspectAlias :: Int -> Int
inspectAlias = check

incrementAlias :: Int -> Int
incrementAlias = bump

hiddenAlias :: Int -> Int
hiddenAlias = hidden

externalAlias :: Int -> Int
externalAlias = external

ordinaryAlias :: Int -> Int
ordinaryAlias = Other.inspect

withOps :: { step :: Int -> Int } -> Int -> Int
withOps ops n = ops.step n + 1

select :: { step :: Int -> Int } -> Int -> Int
select ops = ops.step

pass :: forall a. a -> a
pass a = a
