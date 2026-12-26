module Main where

import Safe.Coerce (coerce)

type RecSyn a = RecSyn a

data UseRec a = UseRec (RecSyn a)

rejectUseRec :: UseRec Int -> UseRec String
rejectUseRec = coerce
