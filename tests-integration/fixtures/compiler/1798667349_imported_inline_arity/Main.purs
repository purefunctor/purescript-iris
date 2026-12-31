-- @inline Data.Maybe.maybe arity=2
-- @inline Data.Maybe.maybe' arity=3
module Main where

import Prelude

import Data.Maybe (Maybe, maybe, maybe')

eager :: (Unit -> Int) -> Maybe Int -> Int
eager f = maybe (f unit) (add 1)

partial :: (Unit -> Int) -> Maybe Int -> Int
partial f = maybe' f (add 1)

saturated :: (Unit -> Int) -> Maybe Int -> Int
saturated f m = maybe' f (add 1) m
