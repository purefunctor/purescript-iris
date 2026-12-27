module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

type With :: Row Type -> Row Type
type With r = (c :: Int | r)

use :: forall s x. ({ p :: Proxy (With s) | x } -> Int) -> Proxy s -> Proxy x
use _ _ = Proxy

open :: forall v. { p :: Proxy v, b :: Int | v } -> Int
open _ = 0

test s = use open s
