module Main where

data Box a = Box a

class Marker a

instance Marker Int

polymorphic :: forall a. a -> (forall b. b -> Box a)
polymorphic a _ = Box a

constrained :: Int -> (Marker Int => Int -> Box Int)
constrained a _ = Box a

infix 5 polymorphic as :~
infix 5 constrained as :?

polymorphicResult :: String -> Int
polymorphicResult (_ :~ _) = 1

constrainedResult :: String -> Int
constrainedResult (_ :? _) = 1
