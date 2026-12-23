module Main where

import Prelude
import Record as Record
import Type.Proxy (Proxy(..))

visit depth payload = if depth == 0 then 0 else count (depth - 1)

count depth = if depth == 0 then 1 else visit depth (Record.get (Proxy :: Proxy "id") { id: 1 })

result :: Int
result = visit 1 "text" + visit 2 true
