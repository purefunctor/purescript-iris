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

class Name a where
  name :: a -> Int

instance Name Int where
  name n = n
else instance c => Name (Dict c) where
  name (Dict inner) = inner
else instance Name a where
  name _ = 0

fromInstance :: Array Int
fromInstance = [ name 1, name (make (Proxy :: Proxy (Value Int => Int)) value), name "other" ]

useGiven :: forall (c :: Constraint). c => Dict c -> Int
useGiven dict = name dict

fromGiven :: Int
fromGiven = useGiven (make (Proxy :: Proxy (Value Int => Int)) value)
