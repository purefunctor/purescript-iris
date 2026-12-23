module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Apply :: forall k. Proxy k -> k
foreign import data Polymorphic :: Proxy (forall j. j -> Type)

infixl 5 type Apply as ^

type Prefix = Apply Polymorphic Int
type Operator = Polymorphic ^ Int
