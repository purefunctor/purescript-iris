module Main where

data Box :: Type -> Type
data Box a = Box

class Value a where
  value :: a

instance Value Int where
  value = 42

class Lookup a b | a -> b

instance Lookup Int (Box (Value Int => Int))

need :: forall a (c :: Constraint). Lookup a (Box (c => Int)) => c => a -> Int
need _ = 0

test :: Int
test = need 1
