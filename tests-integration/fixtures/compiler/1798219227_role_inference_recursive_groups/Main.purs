module Main where

import Safe.Coerce (coerce)

newtype Age = Age Int

data N a = N a
type role N nominal

data P a = P

data List a = Nil | Cons a (List a)
data Loop a = Loop (Loop a)
data Swap a b = Swap (Swap b a) | Leaf a
data Nested a = Nested (Nested (N a))
data NestedP a = NestedP (NestedP (P a))

data MutA a = MutA (MutB a)
data MutB a = MutB (N a) | MutBLoop (MutA a)

data MutP a = MutP (MutQ a)
data MutQ a = MutQ | MutQLoop (MutP a)

data MutR a = MutR (MutS a)
data MutS a = MutS a | MutSLoop (MutR a)

data DeclMutA a = DeclMutA (DeclMutB a)
data DeclMutB a = DeclMutB (DeclMutA a)
type role DeclMutB nominal

data DeclMutC a = DeclMutC (DeclMutD a)
type role DeclMutC nominal
data DeclMutD a = DeclMutD (DeclMutC a)

data DSynN a = DSynN (SynN a)
type SynN a = N a

data DSynP a = DSynP (SynP a)
type SynP a = P a

data DSynVar f a b = DSynVar (SynVar f a b)
type SynVar f a b = f a b

data DSynCycleN :: Type -> Type
data DSynCycleN a = DSynCycleN (SynCycleN a)
type SynCycleN a = N (DSynCycleN a)

data DSynCycleP :: Type -> Type
data DSynCycleP a = DSynCycleP (SynCycleP a)
type SynCycleP a = P (DSynCycleP a)

data DSynCycleR a = DSynCycleR a | DSynCycleRNext (SynCycleR a)
type SynCycleR a = DSynCycleR a

acceptList :: List Age -> List Int
acceptList = coerce

acceptLoop :: Loop Int -> Loop String
acceptLoop = coerce

acceptSwap :: Swap Age Int -> Swap Int Age
acceptSwap = coerce

acceptNested :: Nested Int -> Nested String
acceptNested = coerce

rejectMutA :: MutA Age -> MutA Int
rejectMutA = coerce

acceptMutP :: MutP Int -> MutP String
acceptMutP = coerce

acceptMutR :: MutR Age -> MutR Int
acceptMutR = coerce

rejectDeclMutA :: DeclMutA Age -> DeclMutA Int
rejectDeclMutA = coerce

rejectDeclMutD :: DeclMutD Age -> DeclMutD Int
rejectDeclMutD = coerce

rejectDSynN :: DSynN Age -> DSynN Int
rejectDSynN = coerce

acceptDSynP :: DSynP Int -> DSynP String
acceptDSynP = coerce

rejectDSynCycleN :: DSynCycleN Age -> DSynCycleN Int
rejectDSynCycleN = coerce

acceptDSynCycleP :: DSynCycleP Int -> DSynCycleP String
acceptDSynCycleP = coerce

acceptDSynCycleR :: DSynCycleR Age -> DSynCycleR Int
acceptDSynCycleR = coerce
