module Main where

import Prelude
import Iris.Effect (class Has)

newtype Logger = Logger Int

f :: Show Int => forall @r. Has Logger r => Int -> Int
f x = x

discard :: Int
discard = let _ = f in 17

unused :: Int
unused = let h = f in 19

used :: Int
used = let h = f @(logger :: Logger) in h 23

reverse :: Has Logger (logger :: Logger) => forall a. Show a => a -> a
reverse x = x

nested :: Int
nested = let result = let _ = reverse in 29 in result
