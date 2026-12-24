module Main where

import Prim.Coerce (class Coercible)

data Box a = Box a

instance Coercible Int String

instance Coercible (Box Int)

instance Coercible (Box Int) Array

instance Coercible { a :: Int } (Box Int)

instance Coercible (Box Int) (Box String)

instance Coercible (Box Int) (Box String)
