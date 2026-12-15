module Main where

import Iris.Unique (Key, unique)

guarded :: Key Int
guarded | true = unique

scoped :: Key Int
scoped = key
  where
  key :: Key Int
  key = unique
