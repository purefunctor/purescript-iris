-- @inline export adjustInt(..).adjust arity=1
-- @inline export increment never
module Main where

import Prelude

import Type.Equality (class TypeEquals, to)

increment :: Int -> Int
increment n = n + 1

class Adjust a where
  adjust :: a -> Int

instance adjustInt :: TypeEquals a Int => Adjust a where
  adjust = increment <<< to

first :: Int -> Int
first = adjust

second :: Int -> Int
second = adjust

twice :: Int -> Int
twice n = first (second n)
