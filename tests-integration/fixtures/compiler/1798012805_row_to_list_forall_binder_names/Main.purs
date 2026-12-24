module Main where

import Prim.RowList (class RowToList, Cons, Nil)

data Proxy a = Proxy

rowToList :: forall row list. RowToList row list => Proxy row -> Proxy list
rowToList _ = Proxy

same :: Proxy (identity :: forall a. a -> a) -> Proxy (Cons "identity" (forall b. b -> b) Nil)
same row = rowToList row

different :: Proxy (constant :: forall a b. a -> b -> a) -> Proxy (Cons "constant" (forall c d. c -> d -> d) Nil)
different row = rowToList row
