module Library where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Box a = Box a

data Apply :: forall k. (k -> Type) -> k -> Type
data Apply f a = Apply (Box ? Int)

infixl 4 type Apply as ?
