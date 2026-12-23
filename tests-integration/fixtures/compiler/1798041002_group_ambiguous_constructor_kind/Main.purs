module Main where

data Proxy a = Proxy

data Data = Data (Proxy InData)

data InData a = InData Data

newtype Newtype = Newtype (Proxy InNewtype)

data InNewtype a = InNewtype Newtype

data Record = Record { proxy :: Proxy InRecord, value :: Int }

data InRecord a = InRecord Record
