module Main where

import Prelude

class Conv a b | a -> b where conv :: a -> b
instance Conv String Boolean where conv s = s == "1"

rho n p = if n == 0 then "end" else kappa (n - 1) p

kappa n p = if n == 0 then show [ p, conv "1" ] else rho (n - 1) p

result :: Array String
result = [ rho 1 "not a boolean" ]
