module LongConstraint where

import Prim.Int (class Add)

data Proxy :: Type -> Type
data Proxy a = Proxy

data Box :: Type -> Type
data Box a = Box

class Missing (a :: Type)

class Encode (a :: Type)

instance Missing a => Encode (Box a)

class Same (a :: Type) (b :: Type) | a -> b, b -> a

instance Same a a

class Unwrap (z :: Type) (y :: Type) | z -> y

instance Unwrap (Proxy a) a

class Later (n :: Int) (a :: Type) (b :: Type)

instance Same a b => Later 0 a b
else instance (Add m 1 n, Later m a b) => Later n a b

class Burn (n :: Int)

instance Burn 0
else instance (Add m 1 n, Burn m, Burn m) => Burn n

class Finish (n :: Int) (y :: Type)

instance Encode (Box y) => Finish 0 y
else instance (Add m 1 n, Finish m y) => Finish n y

class First (b :: Type) (z :: Type) (y :: Type)

instance Unwrap z y => First Int z y

class Second (c :: Type) (y :: Type)

instance (Burn 12, Finish 30 y) => Second Int y

class Work (b :: Type) (c :: Type) (z :: Type) (y :: Type)

instance (First b z y, Second c y) => Work b c z y

use ::
  forall b c z y.
  Later 1 b Int =>
  Later 3 c Int =>
  Later 24 z (Proxy Boolean) =>
  Work Int c z y =>
  Work b Int z y =>
  Proxy y ->
  Int
use _ = 0

test :: Encode (Box Boolean) => Int
test = use Proxy
