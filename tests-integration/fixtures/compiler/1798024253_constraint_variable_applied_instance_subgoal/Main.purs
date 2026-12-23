module Main where

data Proxy :: Type -> Type
data Proxy a = Proxy

data Some :: (Type -> Constraint) -> Type -> Type
data Some c a = Some (c a => a -> Int) a

class Value a where
  value :: a -> Int

instance Value Int where
  value n = n

class Order a where
  order :: a -> Int

instance Order Int where
  order _ = 5

make :: forall (c :: Type -> Constraint) a. Proxy (c a => a) -> (c a => a -> Int) -> a -> Some c a
make _ use a = Some use a

class Name a where
  name :: a -> Int

instance (Order a, c a, Value a) => Name (Some c a) where
  name (Some use a) = use a

fromInstance :: Int
fromInstance = name (make (Proxy :: Proxy (Value Int => Int)) value 7)

useGiven :: forall (c :: Type -> Constraint). c Int => Some c Int -> Int
useGiven some = name some

fromGiven :: Int
fromGiven = useGiven (make (Proxy :: Proxy (Value Int => Int)) value 8)
