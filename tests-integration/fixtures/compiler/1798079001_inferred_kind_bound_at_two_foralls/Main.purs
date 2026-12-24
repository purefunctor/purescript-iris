module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data W :: forall k (a :: k). Proxy a
foreign import data Same :: forall k. k -> k -> Type
foreign import data QP :: forall k. Type -> k -> Type
foreign import data AnyP :: forall k (p :: Type) (a :: k) (b :: QP p a). QP p a

data D :: forall (p :: Type). Proxy (AnyP :: QP p Int) -> Proxy (Proxy :: forall x. (forall k (a :: k). Proxy (Same x (W :: Proxy (AnyP :: QP p a))) -> Type) -> Type) -> Type
data D z y = End | D (D z y)

newtype N :: forall (p :: Type). Proxy (AnyP :: QP p Int) -> Proxy (Proxy :: forall x. (forall k (a :: k). Proxy (Same x (W :: Proxy (AnyP :: QP p a))) -> Type) -> Type) -> Type
newtype N z y = N (Proxy (N z y))

data M z y = M (D z y)
