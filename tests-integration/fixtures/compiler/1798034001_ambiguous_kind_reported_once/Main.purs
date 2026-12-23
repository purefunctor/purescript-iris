module Main where

import Library (K)

foreign import data Z :: K

type Synonym = Z

data Field = Field Z

data Parameter (a :: K) = Parameter

class Class a where
  member :: Z -> a
