module Main where

import Prim.Row (class Cons, class Union)

data P (r :: Row Type) = P

data Proxy a = Proxy

class Same a b | a -> b

instance Same a a

same :: forall a b. Same a b => Proxy a -> Proxy b -> Int
same _ _ = 0

needCons :: forall r t. Cons "x" (Array Int) r t => P r -> P t -> Int
needCons _ _ = 0

withCons :: forall u. Proxy u -> (forall a r. Cons "x" a r (x :: Array u) => Proxy a -> Int) -> Int
withCons _ _ = 0

consField :: Int
consField = withCons Proxy (\a -> same a (Proxy :: Proxy (Array String)))

withUnion :: forall u. Proxy u -> (forall r t. Union (x :: Array u) r t => P r -> P t -> Int) -> Int
withUnion _ _ = 0

unionOutput :: Int
unionOutput = withUnion Proxy (\r t -> needCons r t)
