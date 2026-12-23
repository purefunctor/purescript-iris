module Main where

data Proxy a = Proxy

class Same a where
  same :: Same a => Proxy a -> Proxy a

class Other a where
  other :: forall b. Other b => Proxy b -> Proxy a

useSame :: forall a. Same a => Proxy a -> Proxy a
useSame proxy = same proxy

useOther :: forall a. Other a => Proxy a -> Proxy a
useOther proxy = other proxy
