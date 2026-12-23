module Library where

data Proxy a = Proxy

type Const a b = a

type Synonym = forall (a :: Const Type Proxy). Proxy a -> Int

class Member a where
  member :: forall (b :: Const Type Proxy). Proxy b -> a

data Constructor = Constructor (forall (a :: Const Type Proxy). Proxy a)
