module Main where

data T0 :: Type -> Type
data T0 a = T0 (forall (a1 :: T0 Int) (a2 :: T1 a1) (a3 :: T2 a2) (a4 :: T3 a3). T4 a4)

data T4 :: forall (a1 :: T0 Int) (a2 :: T1 a1) (a3 :: T2 a2). T3 a3 -> Type
data T4 a = T4

data T2 :: forall (a1 :: T0 Int). T1 a1 -> Type
data T2 a = T2

data T3 :: forall (a1 :: T0 Int) (a2 :: T1 a1). T2 a2 -> Type
data T3 a = T3

data T1 :: T0 Int -> Type
data T1 a = T1
