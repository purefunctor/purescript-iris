module Main where

import Safe.Coerce (coerce)

newtype Age = Age Int

data P a = P

data F f a b = F (f a b)

data G a b = G a b
type role G representational nominal

data AppConst2 f a = AppConst2 (f (P a))

class Cls a

data ConstrainedVar f a = ConstrainedVar (Cls (f a) => Int)
data ConstrainedP a = ConstrainedP (Cls (P a) => Int)
data ConstrainedInP a = ConstrainedInP (P (Cls a => Int))
data ConstrainedInner a b = ConstrainedInner (Cls a => P b)
data ConstrainedInnerRepr a b = ConstrainedInnerRepr (Cls a => b)

rejectFG :: F G Int Age -> F G Int Int
rejectFG = coerce

rejectAppConst2 :: AppConst2 Array Age -> AppConst2 Array Int
rejectAppConst2 = coerce

rejectConstrainedP :: ConstrainedP Age -> ConstrainedP Int
rejectConstrainedP = coerce

acceptConstrainedInP :: ConstrainedInP Int -> ConstrainedInP String
acceptConstrainedInP = coerce

acceptConstrainedInner :: ConstrainedInner Int Int -> ConstrainedInner Int String
acceptConstrainedInner = coerce

acceptConstrainedInnerRepr :: ConstrainedInnerRepr Int Age -> ConstrainedInnerRepr Int Int
acceptConstrainedInnerRepr = coerce
