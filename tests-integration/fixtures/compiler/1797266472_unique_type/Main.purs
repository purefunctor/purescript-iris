module Main where

import Iris.Unique (Key, unique)
import Safe.Coerce (coerce)

newtype Label = Label Int

poly :: forall a. Key (Array a)
poly = unique

unresolved = unique

cast :: Key Int -> Key Label
cast = coerce
