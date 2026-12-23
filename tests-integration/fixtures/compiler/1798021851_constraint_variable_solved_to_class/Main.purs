module Main where

data Box :: Type -> Type
data Box a = Box

class Value a where
  value :: a

instance Value Int where
  value = 42

need :: forall (c :: Constraint). c => Box (c => Int) -> Int
need _ = 0

box :: Box (Value Int => Int)
box = Box

apply :: forall a b. (a -> b) -> a -> b
apply f a = f a

fromArgument :: Int
fromArgument = need box

fromLaterArgument :: Int
fromLaterArgument = apply need box

fromGiven :: Value Int => Int
fromGiven = need box
