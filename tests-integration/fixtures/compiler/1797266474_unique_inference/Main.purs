module Main where

import Iris.Unique (Key, class Unique, unique)
import Type.Proxy (Proxy(..))

class First a b | a -> b
instance First Int String

class Second a b | a -> b
instance Second String Boolean

chained :: forall a b c. Unique c => Second b c => First a b => Proxy a -> Key c
chained _ = unique

key = chained (Proxy :: Proxy Int)
