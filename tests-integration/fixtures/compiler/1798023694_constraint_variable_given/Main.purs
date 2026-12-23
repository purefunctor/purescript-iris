module Main where

data Proxy :: Type -> Type
data Proxy a = Proxy

data Dict :: Constraint -> Type
data Dict c = Dict (c => Int)

class Value a where
  value :: a

instance Value Int where
  value = 42

class Other a where
  other :: a

instance Other Int where
  other = 7

make :: forall (c :: Constraint). Proxy (c => Int) -> (c => Int) -> Dict c
make _ inner = Dict inner

run :: forall (c :: Constraint). c => Dict c -> Int
run (Dict inner) = inner

use :: forall (c :: Constraint). c => Dict c -> Int
use dict = run dict

useBoth :: forall (c :: Constraint) (d :: Constraint). c => d => Dict d -> Dict c -> Array Int
useBoth second first = [ run first, run second ]

test :: Array Int
test = useBoth
  (make (Proxy :: Proxy (Other Int => Int)) other)
  (make (Proxy :: Proxy (Value Int => Int)) value)
