module Main where

import Safe.Coerce (coerce)

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Wrapped a = Wrapped (Proxy a)

foreign import data Tag :: forall k. k -> Type

type role Tag phantom

proxy :: Proxy Int -> Proxy Array
proxy = coerce

wrapped :: Wrapped Int -> Wrapped Array
wrapped = coerce

tag :: Tag Int -> Tag Array
tag = coerce
