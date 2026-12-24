module Main where

import Prim.Coerce (class Coercible)
import Safe.Coerce (coerce)

newtype Age = Age Int

derive newtype instance Coercible Int Age

newtype Wrap a = Wrap a

derive newtype instance Coercible a b => Coercible a (Wrap b)

age :: Age
age = coerce 1

wrap :: Wrap Int
wrap = coerce (Age 1)
