module Main where

data Proxy a = Proxy

class C a where
  c :: Proxy a -> S a

type S a = { d :: D a, n :: N a }
data D a = D (C a => N a) | Stop
newtype N a = N (D a)

instance C Array where
  c _ = { d: Stop, n: N Stop }

checked :: forall a. C a => Proxy a -> D a
checked proxy = case (c proxy).d of
  D constrained -> case constrained of
    N inner -> inner
  Stop -> Stop

inferred proxy = (c proxy).n

useChecked = checked (Proxy :: Proxy Array)
useInferred = inferred (Proxy :: Proxy Array)
