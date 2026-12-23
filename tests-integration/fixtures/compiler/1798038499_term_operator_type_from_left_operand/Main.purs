module Main where

data Box a = Box a

unbox :: forall a. Box a -> a
unbox (Box a) = a

infixl 5 unbox as ^

class Describe a where
  describe :: a -> String

instance Describe Int where
  describe _ = "int"

polymorphic :: Box (forall a. a -> Int) -> Int
polymorphic box = box ^ "argument"

constrained :: Box (forall a. Describe a => a -> String) -> String
constrained box = box ^ 1

chained :: Box (forall a. a -> Box (forall b. b -> Int)) -> Int
chained box = box ^ "first" ^ true

section :: Box (forall a. a -> Int) -> String -> Int
section box = (box ^ _)
