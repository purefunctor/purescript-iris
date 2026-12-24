module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data MakeProxy :: forall k (a :: k). Proxy a

foreign import data IntProxy :: Proxy Int

data Data :: forall k q. k -> Proxy q -> Type
data Data a p = Nil | Data (Data a (MakeProxy :: Proxy a))

data_ :: Data String IntProxy
data_ = Data Nil

newtype Newtype :: forall k q. k -> Proxy q -> Type
newtype Newtype a p = Newtype (Array (Newtype a (MakeProxy :: Proxy a)))

newtype_ :: Newtype String IntProxy
newtype_ = Newtype []

data Recursive :: forall q. Proxy q -> Type
data Recursive p = End | Recursive (Recursive p)

recursive :: Recursive IntProxy
recursive = Recursive End
