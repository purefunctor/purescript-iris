module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data MakeProxy :: forall k (a :: k). Proxy a

data Left :: forall q. Proxy q -> Type
data Left p = Left (Right (MakeProxy :: Proxy Int)) (Right (MakeProxy :: Proxy "x"))

data Right :: forall q. Proxy q -> Type
data Right p = Right (Left (MakeProxy :: Proxy 1)) (Left p)

class First :: forall q. Proxy q -> Constraint
class First p where
  first :: Second (MakeProxy :: Proxy Int) => Second (MakeProxy :: Proxy "x") => Proxy p

class Second :: forall q. Proxy q -> Constraint
class Second p where
  second :: First (MakeProxy :: Proxy 1) => First p => Proxy p
