module Main where

data Proxy a = Proxy

class Show a

class Eq a

need :: forall (c :: Type -> Constraint) a. c a => Proxy c -> Proxy a -> Int
need _ _ = 0

renamed :: forall (c :: Type -> Constraint). c (forall a. a -> a) => Proxy c -> Int
renamed proxy = need proxy (Proxy :: Proxy (forall b. b -> b))

different :: forall (c :: Type -> Constraint). c (forall a. a -> a) => Proxy c -> Int
different proxy = need proxy (Proxy :: Proxy (forall b. b -> Int))

differentConstraint :: forall (c :: Type -> Constraint). c (forall a. Show a => a -> a) => Proxy c -> Int
differentConstraint proxy = need proxy (Proxy :: Proxy (forall a. Eq a => a -> a))
