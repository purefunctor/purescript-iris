module Main where

data Proxy a = Proxy

type Synonym = Proxy missing

data Field = Field (Proxy missing)

data Parameter (a :: forall z. Proxy missing) = Parameter

class Super a

class Super (Proxy missing) <= Class a where
  member :: Proxy missing -> a
