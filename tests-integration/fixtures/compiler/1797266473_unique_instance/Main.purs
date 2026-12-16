module Main where

import Iris.Unique (Key, class Unique, unique)

data Label = Label

key :: Key Label
key = unique

instance supplied :: Unique Label where
  unique = key

newtype Wrapped a = Wrapped a
newtype Count = Count Int

derive newtype instance Unique a => Unique (Wrapped a)
derive newtype instance Unique Count
