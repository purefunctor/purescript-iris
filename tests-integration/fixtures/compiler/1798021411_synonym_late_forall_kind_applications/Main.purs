module Main where

import Library (Ignore, Proxy(..), type (<+))

type Apply :: (Type -> Type) -> Type -> Type
type Apply f a = f a

imported :: Ignore Int "x"
imported = Proxy :: Proxy "x"

operator :: Int <+ "x"
operator = Proxy :: Proxy "x"

partial :: Apply (Ignore Int) String
partial = Proxy :: Proxy String
