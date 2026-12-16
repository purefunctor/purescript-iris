module Main where

import Iris.Unique (Key, class Unique, unique)

class Unique a <= Named a

instance Named Int

class Stored a where
  stored :: Key a

instance Stored Int where
  stored = unique
