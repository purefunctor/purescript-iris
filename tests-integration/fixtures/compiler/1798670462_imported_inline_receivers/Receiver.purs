-- @inline export checked never
-- @inline export inspectAlias never
-- @inline export viaAlias never
-- @inline export viaPartial never
-- @inline export invoke never
-- @inline export composeWith never
-- @inline export addLimit never
module Receiver where

import Prelude

import Data.Function.Uncurried (Fn2, runFn2)

foreign import inspect :: Int -> Int
foreign import difference :: Fn2 Int Int Int
foreign import offset :: Int -> Int -> Int
foreign import limit :: Int

inspectAlias :: Int -> Int
inspectAlias = inspect

partial :: Int -> Int
partial = offset 3

checked :: Int -> Int
checked x = inspect x + 1

viaAlias :: Int -> Int
viaAlias x = inspectAlias x

viaPartial :: Int -> Int
viaPartial x = partial x + 1

invoke :: (Int -> Int) -> Int -> Int
invoke f x = f x

invoke2 :: Fn2 Int Int Int -> Int -> Int -> Int
invoke2 f x y = runFn2 f x y

composeWith :: (Int -> Int) -> Int -> Int
composeWith f = partial <<< f

addLimit :: Int -> Int
addLimit x = x + limit
