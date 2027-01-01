-- @inline export whenLess arity=3
-- @inline export whenPositive arity=3
-- @inline export whenBoth arity=3
-- @inline export whenGeneric arity=4
-- @inline export orElse arity=1
-- @inline export ordered arity=1
module Strict where

import Prelude

import Opaque (call)

whenLess :: Int -> Int -> (Unit -> Int) -> Int
whenLess x y k = if call (<) x y then k unit else x

whenPositive :: Int -> Int -> (Unit -> Int) -> Int
whenPositive x y k = if call (+) x y > 0 then k unit else x

whenBoth :: Boolean -> Boolean -> (Unit -> Int) -> Int
whenBoth x y k = if call (&&) x y then k unit else 7

whenGeneric :: forall a. HeytingAlgebra a => (a -> Boolean) -> a -> (Unit -> a) -> (Unit -> Int) -> Int
whenGeneric test x f k = if test (x && f unit) then k unit else 7

ordered :: forall a. HeytingAlgebra a => (Int -> a) -> a
ordered f = f 1 && f 2

run :: (Boolean -> Boolean -> Boolean) -> Boolean -> (Int -> Boolean) -> Boolean
run op x f = op x (f 1)

orElse :: (Int -> Boolean) -> Boolean
orElse f = run (||) true f
