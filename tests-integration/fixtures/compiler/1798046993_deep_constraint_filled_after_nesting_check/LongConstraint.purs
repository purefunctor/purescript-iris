module LongConstraint where

import Prim.Int (class Add)

data Z

data S :: Type -> Type
data S a = S

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

class Build (n :: Int) a | n -> a

instance Build 0 Z
else instance (Add m 1 n, Build m a) => Build n (S a)

build :: forall n a. Build n a => Proxy n -> Proxy a
build _ = Proxy

class End

class Same a b | a -> b, b -> a

instance Same a a

class Later (n :: Int) a b

instance Same a b => Later 0 a b
else instance (Add m 1 n, Later m a b) => Later n a b

class Count (n :: Int) a

instance End => Count 0 a
else instance (Add m 1 n, Count m a) => Count n a

class Resume a

instance Count 1100 (S a) => Resume (S a)

class Both a

instance (Count 1100 Z, Resume a) => Both a

both :: forall a b. Later 1200 a b => Both a => Proxy b -> Int
both _ = 0

test :: Int
test = both (build (Proxy :: Proxy 300))
