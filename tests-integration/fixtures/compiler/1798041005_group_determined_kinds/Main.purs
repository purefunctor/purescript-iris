module Main where

data Proxy a = Proxy

data Bound a = Bound (Proxy a) (Shared a)

data Shared a = Shared (Bound a)

data Annotated = Annotated (Proxy Parameter)

data Parameter (a :: Type) = Parameter Annotated

data Applied = Applied (Proxy Argument) (Argument Int)

data Argument a = Argument Applied

class Class a where
  member :: Proxy a -> Constrained a

data Constrained a = Constrained (forall b. Class a => b)
