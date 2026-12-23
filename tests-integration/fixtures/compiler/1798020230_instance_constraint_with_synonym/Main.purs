module Main where

data Box a = Box a

type Id a = a

class Describe a where
  describe :: a -> String

instance Describe Int where
  describe _ = "Int"

class Outer a where
  outer :: a -> String

instance Describe (Id a) => Outer (Box a) where
  outer (Box a) = describe a

test :: String
test = outer (Box 1)
