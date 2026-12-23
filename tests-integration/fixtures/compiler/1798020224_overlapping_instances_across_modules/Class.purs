module Class where

class C a b c | a b -> c where
  c :: a -> b -> c
