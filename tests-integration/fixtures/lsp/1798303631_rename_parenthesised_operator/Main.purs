module Main where

import Lib (value, (<?>))
--           ?      ?/
import Lib as L

x = (<?>) 1 2
--   ?/

y = 1 <?> 2
--    ?/

z = L.(<?>) 1 2
--     ?
