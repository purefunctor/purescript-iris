module Main where

import Prim.Row (class Cons)
import Prim.RowList (class RowToList, Cons, Nil, RowList)

data Proxy :: Row Type -> Type
data Proxy r = Proxy

class Grow (r :: Row Type) where
  grow :: Proxy r -> Int

class GrowList (l :: RowList Type) (r :: Row Type)

class Pause (r :: Row Type)

class PauseAgain (r :: Row Type)

instance (RowToList r l, GrowList l r) => Grow r where
  grow _ = 0

instance GrowList Nil r
else instance (Cons "z" Int r s, Pause s) => GrowList (Cons label a tail) r

instance PauseAgain r => Pause r

instance Grow r => PauseAgain r

test :: Int
test = grow (Proxy :: Proxy (a :: Int))
