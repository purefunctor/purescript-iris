module Main where

import Safe.Coerce (coerce)

data P a = P

data G a = G (P a)

direct :: P Int -> P String
direct = coerce

nested :: G Int -> G String
nested = coerce
