module Main where

data Proxy a = Proxy

type Missing = forall a. Proxy a -> NotInScope

data Parameter (a :: forall z. NotInScope z -> Type) = Parameter
