module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Box a = Box a

infixr 5 type Alias as <&>
infixr 5 type Apply as <#>

type Alias :: forall k. (k -> Type) -> k -> Type
type Alias f a = f <#> a

data Apply :: forall k. (k -> Type) -> k -> Type
data Apply f a = Apply (f a) Uses

data Uses = Uses (Box <&> Int) (Proxy <&> "a")

alias :: Uses -> Apply Proxy "a"
alias (Uses _ a) = a
