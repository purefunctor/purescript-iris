module Main where

import Iris.Unique (Key, class Unique, unique)
import Type.Proxy (Proxy(..))

class First a b | a -> b
instance First Int String

class Second a b | a -> b
instance Second String Boolean

chained :: forall a b c. Unique c => Unique c => Second b c => First a b => Proxy a -> Key c
chained _ = unique

duplicate = chained (Proxy :: Proxy Int)

converge :: forall a b c d. Unique c => Unique d => Second b c => Second b d => First a b => Proxy a -> { left :: Key c, right :: Key d }
converge _ = { left: unique, right: unique }

converged = converge (Proxy :: Proxy Int)
