module Main where

import Safe.Coerce (coerce)

newtype Age = Age Int

data N a = N a
type role N nominal

data P a = P
data R a = R a

data D a = D (N a)
data E a = E (P a)
data DR a = DR (R a)

data NP a = NP (N (P a))
data PN a = PN (P (N a))
data RP a = RP (R (P a))
data NR a = NR (N (R a))

data RecN a = RecN { x :: N a }
data RecP a = RecP { x :: P a }
data ArrN a = ArrN (Array (N a))
data ArrP a = ArrP (Array (P a))
data FnNP a b = FnNP (N a -> P b)
data RowInN (r :: Row Type) = RowInN (N (Record r))
data RowInP (r :: Row Type) = RowInP (P (Record r))

foreign import data FN :: Type -> Type
type role FN nominal
foreign import data FR :: Type -> Type
type role FR representational
foreign import data FP :: Type -> Type
type role FP phantom
foreign import data FU :: Type -> Type

data DFN a = DFN (FN a)
data DFR a = DFR (FR a)
data DFP a = DFP (FP a)
data DFU a = DFU (FU a)

foreign import data Id :: forall k. k -> k
type role Id phantom
data Excess :: Type -> Type
data Excess a = Excess (Id Array a)

rejectD :: D Age -> D Int
rejectD = coerce

acceptE :: E Int -> E String
acceptE = coerce

rejectNP :: NP Age -> NP Int
rejectNP = coerce

acceptPN :: PN Int -> PN String
acceptPN = coerce

acceptRP :: RP Int -> RP String
acceptRP = coerce

rejectNR :: NR Age -> NR Int
rejectNR = coerce

rejectExcess :: Excess Int -> Excess Age
rejectExcess = coerce
