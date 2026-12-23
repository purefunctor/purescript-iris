module Main where

data Proxy a = Proxy

data D f = D (forall (x :: D Proxy). Q x) | Stop
data Q (x :: D Proxy) = Q

stop :: forall (x :: D Proxy). Q x -> D Proxy
stop _ = Stop
