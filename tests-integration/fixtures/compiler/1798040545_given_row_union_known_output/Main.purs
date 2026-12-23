module Main where

import Prim.Row (class Union)

data P (r :: Row Type) = P

data Proxy (a :: Type) = Proxy

class Same (a :: Type) (b :: Type) | a -> b

instance Same a a

same :: forall a b. Same a b => Proxy a -> Proxy b
same _ = Proxy

withUnion :: forall t v. P t -> (forall l r. Union (x :: Int | l) r t => P l -> P r -> Proxy v) -> Proxy v
withUnion _ _ = Proxy

outerOutput :: forall t. P t -> Proxy (P t)
outerOutput q = same (withUnion q (\_ _ -> same (Proxy :: Proxy (P t))))
