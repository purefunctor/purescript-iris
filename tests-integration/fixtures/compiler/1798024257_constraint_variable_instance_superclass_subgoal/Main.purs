module Main where

data Proxy :: Type -> Type
data Proxy a = Proxy

data Dict :: Constraint -> Type
data Dict c = Dict (c => Int)

class Value a where
  value :: a

instance Value Int where
  value = 42

make :: forall (c :: Constraint). Proxy (c => Int) -> (c => Int) -> Dict c
make _ inner = Dict inner

class Super (c :: Constraint) a where
  super :: Dict c -> a -> Int

instance c => Super c Int where
  super (Dict inner) _ = inner

class (c, Super c a) <= Below (c :: Constraint) a where
  below :: Dict c -> a -> Int

instance c => Below c Int where
  below _ n = n

useSuperclass :: forall (c :: Constraint) a. Below c a => Dict c -> a -> Int
useSuperclass dict a = super dict a

test :: Int
test = useSuperclass (make (Proxy :: Proxy (Value Int => Int)) value) 0
