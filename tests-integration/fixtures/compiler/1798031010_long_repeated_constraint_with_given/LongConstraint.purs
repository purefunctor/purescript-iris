module LongConstraint where

import Prim.Int (class Add)

data Proxy :: Type -> Type
data Proxy a = Proxy

data Box :: Type -> Type
data Box a = Box

class Leaf a

class Nested a

instance Leaf a => Nested (Box a)

class End

class Countdown (n :: Int) a b | n a -> b

instance End => Countdown 0 a a
else instance (Add m 1 n, Countdown m a b) => Countdown n a b

class Outer a where
  outer :: Proxy a -> Int

instance (Countdown 5100 a b, Nested (Box b)) => Outer a where
  outer _ = 0

test :: forall a. Nested (Box a) => Proxy a -> Array Int
test p = [ outer p, outer p ]
