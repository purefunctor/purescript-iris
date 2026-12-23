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

instance c => Name (Dict c) where
  name (Dict inner) = inner

data Supplier :: Constraint -> Type
data Supplier c = Supplier ((c => Int) -> Int)

makeSupplier :: forall (c :: Constraint). Proxy (c => Int) -> ((c => Int) -> Int) -> Supplier c
makeSupplier _ supply = Supplier supply

supply :: forall (c :: Constraint). Supplier c -> (c => Int) -> Int
supply (Supplier run) inner = run inner

data Key :: Constraint -> Type
data Key c = Key (Dict c)

class Lookup a b | a -> b where
  lookup :: a -> b

instance Lookup (Key c) (Dict c) where
  lookup (Key dict) = dict

withLookup :: forall a b r. Lookup a b => a -> (b -> r) -> r
withLookup key use = use (lookup key)

supplyTwice :: forall (c :: Constraint). Supplier c -> Key c -> Array Int
supplyTwice supplier key =
  withLookup key \dict -> [ supply supplier (name dict), supply supplier (name dict) ]

supplyValue :: (Value Int => Int) -> Int
supplyValue inner = inner

test :: Array Int
test = supplyTwice
  (makeSupplier (Proxy :: Proxy (Value Int => Int)) supplyValue)
  (Key (make (Proxy :: Proxy (Value Int => Int)) value))
