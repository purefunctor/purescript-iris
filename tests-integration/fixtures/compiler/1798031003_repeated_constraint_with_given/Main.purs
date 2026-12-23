module Main where

import Prim.RowList (class RowToList, Cons, Nil, RowList)

class Encode a where
  encode :: a -> String

data Option :: Type -> Type
data Option a = None | Some a

instance Encode a => Encode (Option a) where
  encode _ = "option"

class LastField (l :: RowList Type) a | l -> a

instance LastField (Cons s a Nil) a
else instance LastField t a => LastField (Cons s b t) a

class Last (r :: Row Type) where
  encodeLast :: Record r -> String

instance (RowToList r l, LastField l a, Encode (Option a)) => Last r where
  encodeLast _ = encode (None :: Option a)

labels ::
  forall a.
  Encode (Option a) =>
  { f0 :: String
  , f1 :: String
  , f2 :: String
  , f3 :: String
  , f4 :: String
  , f5 :: String
  , f6 :: String
  , f7 :: String
  , f8 :: String
  , z :: a
  } ->
  Array String
labels record = [ encodeLast record, encodeLast record ]
