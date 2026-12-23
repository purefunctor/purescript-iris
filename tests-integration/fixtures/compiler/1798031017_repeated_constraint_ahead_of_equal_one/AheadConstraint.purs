module AheadConstraint where

import Prim.Int (class Add)

data Proxy :: Type -> Type
data Proxy a = Proxy

data Box :: Type -> Type
data Box a = Box

class Leaf :: Type -> Constraint
class Leaf a

class Nested :: Type -> Constraint
class Nested a where
  nested :: Proxy a -> Int

instance Leaf a => Nested (Box a) where
  nested _ = 0

class Same :: Type -> Type -> Constraint
class Same a b | a -> b

instance Same a a

class End

class Countdown :: Int -> Type -> Type -> Constraint
class Countdown n a b | n a -> b

instance End => Countdown 0 a a
else instance (Add m 1 n, Countdown m a b) => Countdown n a b

class Unbox :: Type -> Type -> Constraint
class Unbox boxed inner

instance Same a inner => Unbox (Box a) inner

class Outer :: Type -> Type -> Type -> Constraint
class Outer start boxed inner where
  outer :: Proxy start -> Proxy boxed -> Proxy inner -> Int

instance (Countdown 5100 start end, Unbox boxed inner) => Outer start boxed inner where
  outer _ _ _ = 0

class Start :: Type -> Constraint
class Start start where
  start :: Proxy start -> Int

instance Same Int start => Start start where
  start _ = 0

class Use :: Type -> Constraint
class Use inner where
  use :: Proxy inner -> Int

instance Nested (Box inner) => Use inner where
  use _ = nested (Proxy :: Proxy (Box inner))

test :: forall a. Nested (Box a) => Proxy (Box a) -> Array Int
test boxed =
  (\first inner -> [ outer first boxed inner, start first, use inner, outer first boxed inner ])
    Proxy
    Proxy
