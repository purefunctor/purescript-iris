module Main where

import Prim.Symbol (class Append)

data Proxy :: Type -> Type
data Proxy a = Proxy

data T :: Symbol -> Type -> Type
data T s a = T

class Missing a

class Endless a

instance
  ( Missing a
  , Append s "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz" t
  , Endless (T t a)
  ) =>
  Endless (T s a)

class Same a b | b -> a

instance Same a a

class SolveLater a

class SolveLast a

instance SolveLast a => SolveLater a
instance Same a Int => SolveLast a

run :: forall a. Endless (T "" a) => Missing a => SolveLater a => Proxy a -> Int
run _ = 0

test :: Int
test = run Proxy
