module Main where

data Proxy a = Proxy

data Data :: Type -> Type
data Data a b = Data (Proxy b)

data Annotated :: Type -> Type
data Annotated a (b :: Proxy Proxy) = Annotated (Proxy b)

data Applied :: Type -> Type
data Applied a f = Applied (f Int)

type Synonym :: Type -> Type
type Synonym a b = Proxy b

class Class :: Type -> Constraint
class Class a b where
  member :: Proxy b -> a
