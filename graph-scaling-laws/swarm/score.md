| id | ok | n | claim | statistic |
|---|---|---|---|---|
| T1a | pass | 32 | max flooding (exact agents) finishes in ecc(argmax) rounds | 32/32 equal |
| T1b | FAIL | 93 | LLM max flooding reaches every agent within the run (>= 70% of runs) | 18/93 complete, mean final fraction holding the max = 0.58 |
| T1c | pass | 18 | completed LLM max runs: rounds rank with ecc(argmax) (rho >= 0.7) | rho = 0.96 |
| T2a | FAIL | 31 | exact (integer-rounded) averaging: rounds to 10% within 1 round of the real-valued operator on the same x0 | 27/31 within 1 |
| T2a' | FAIL | 31 | exact averaging: rounds to 10% within max(1, 25%) of the eigenmode expectation over random x0 | 26/31 within |
| T2b | FAIL | 315 | LLM averaging: rounds to 10% rank with the spectral prediction (rho >= 0.7) | rho = 0.59 |
| T2c | FAIL | 315 | control: S_vn - log2 n predicts rounds worse than the spectral prediction (|rho_S| < rho_pred); raw gap shown for reference | rho_S = -0.68 vs rho_pred = 0.59 (raw gap rho = -0.21) |
| T3a | pass | 25 | noisy:sigma agents: steady MSD within 1.5x of prediction | 25/25 within, median obs/pred = 0.95 |
| T3b | FAIL | 154 | LLM agents: steady MSD within 3x of prediction | 103/154 within, median obs/pred = 2.56 |
| T3c | pass | 220 | LLM agents: steady MSD ranks with prediction (rho >= 0.7) | rho = 0.97 |
| T3d | FAIL | 220 | LLM agents: steady MSD ranks with tr(L+)/n alone (rho >= 0.5) | rho = 0.46 |
| T6a | FAIL | 315 | LLM drift |pi-mean(final) - pi-mean(x0)| within 3x of independent-error sqrt(sum pi_i^2 e_it^2) | 79/315 within, median obs/pred = 5.74 |
| T6b | FAIL | 315 | LLM drift ranks with sum pi_i^2 (hubs concentrate error; rho >= 0.5) | rho = -0.17 |
| T4 | FAIL | 26 | load: round-1 mean |error| per call rises with inputs k (rho >= 0.7) | llm:google/gemma-3-12b-it: rho = 0.16 [k: |err|/bias 2:133/+2 3:128/-46 4:126/-72 5:92/-52 7:60/-28 9:51/-24 11:53/-28 13:47/-18 15:41/-24 17:45/-22 19:47/-25 24:50/-50 31:54/-27 64:20/+18 128:38/-24 192:14/-14 256:20/-12 320:23/+23 384:46/+46 388:46/+46 392:506/+506 400:505/+505 416:509/+509 448:505/+505 480:503/+503 512:503/+503] |
| T4 | FAIL | 36 | load: round-1 mean |error| per call rises with inputs k (rho >= 0.7) | llm:google/gemma-3-4b-it: rho = 0.51 [k: |err|/bias 2:111/-83 3:106/+25 4:119/-3 5:104/+39 7:86/+32 9:86/+47 11:78/+54 12:137/+111 13:106/+85 15:137/+123 16:64/+60 17:107/+88 18:45/+45 19:63/+40 22:35/+35 24:60/+54 25:88/+68 26:134/+134 28:56/+56 30:16/-16 31:133/+118 34:33/+33 36:255/+255 37:163/+127 39:163/+140 40:255/+255 41:156/+131 44:157/+157 52:73/-73 64:192/+183 65:161/+155 128:189/+189 256:119/+119 384:169/+169 448:168/+168 512:148/+148] |
| T4 | FAIL | 29 | load: round-1 mean |error| per call rises with inputs k (rho >= 0.7) | llm:meta-llama/llama-3.1-8b-instruct: rho = 0.25 [k: |err|/bias 2:90/-49 3:98/-34 4:84/-34 5:80/-23 7:112/-66 9:118/-63 11:106/-38 12:111/-14 13:113/-47 15:72/-4 17:99/-27 19:79/-14 31:63/-13 32:22/-6 48:121/-121 49:81/-0 64:209/-31 128:298/-116 160:308/-203 176:363/-177 192:107/-44 208:365/-269 224:259/-106 240:370/-179 256:152/-96 264:263/-111 384:90/-90 448:62/+62 512:62/-32] |
| T4 | pass | 27 | load: round-1 mean |error| per call rises with inputs k (rho >= 0.7) | llm:mistralai/ministral-8b-2512: rho = 0.89 [k: |err|/bias 2:109/-54 3:144/-91 4:171/-70 5:131/-63 7:132/-27 9:132/+15 11:159/+52 12:184/+33 13:162/+53 15:184/+58 17:190/+79 19:212/+93 21:211/+99 25:229/+108 29:236/+96 31:265/+132 32:190/-190 37:314/+248 48:287/+287 64:335/+16 128:291/+282 192:330/+195 256:299/+172 384:208/+208 448:307/+307 480:305/+305 512:304/+304] |
| T5 | pass | 7 | tokens to 10% on rand:n:d is lowest at d in 4..=10 | llm:google/gemma-3-12b-it n=64: best d = 10 [d:tokens 4:21027 6:17543 8:16057 10:13536 12:15052 16:18091 18:19741] |
| T5 | pass | 6 | tokens to 10% on rand:n:d is lowest at d in 4..=10 | llm:google/gemma-3-12b-it n=256: best d = 10 [d:tokens 4:132352 6:70220 8:64252 10:54252 12:60319 16:72494] |
| T5 | pass | 6 | tokens to 10% on rand:n:d is lowest at d in 4..=10 | llm:google/gemma-3-12b-it n=512: best d = 10 [d:tokens 4:168253 6:140460 8:128549 10:108479 12:120645 16:145003] |
| T5 | pass | 9 | tokens to 10% on rand:n:d is lowest at d in 4..=10 | llm:google/gemma-3-4b-it n=64: best d = 10 [d:tokens 4:33848 6:19718 8:18382 10:14028 12:25596 16:18273 24:24566 38:126288 40:117602] |
| T5 | pass | 6 | tokens to 10% on rand:n:d is lowest at d in 4..=10 | llm:google/gemma-3-4b-it n=256: best d = 10 [d:tokens 4:87290 6:72409 8:65981 10:55948 12:61826 16:74135] |
| T5 | pass | 6 | tokens to 10% on rand:n:d is lowest at d in 4..=10 | llm:google/gemma-3-4b-it n=512: best d = 10 [d:tokens 4:248127 6:175365 8:133064 10:111868 12:123896 16:148075] |
| T5 | pass | 5 | tokens to 10% on rand:n:d is lowest at d in 4..=10 | llm:meta-llama/llama-3.1-8b-instruct n=64: best d = 6 [d:tokens 4:25406 6:16639 8:19818 12:24666 16:21767] |
| T5 | pass | 6 | tokens to 10% on rand:n:d is lowest at d in 4..=10 | llm:meta-llama/llama-3.1-8b-instruct n=256: best d = 8 [d:tokens 4:76467 6:81758 8:69576 10:74255 12:97564 16:86317] |
| T5 | pass | 6 | tokens to 10% on rand:n:d is lowest at d in 4..=10 | llm:meta-llama/llama-3.1-8b-instruct n=512: best d = 8 [d:tokens 4:156076 6:154753 8:135221 10:181564 12:230221 16:297290] |
| T5 | FAIL | 8 | tokens to 10% on rand:n:d is lowest at d in 4..=10 | llm:mistralai/ministral-8b-2512 n=64: best d = 16 [d:tokens 4:24924 6:25058 8:29160 10:24921 12:18584 16:16913 24:22960 36:21416] |
| T5 | FAIL | 7 | tokens to 10% on rand:n:d is lowest at d in 4..=10 | llm:mistralai/ministral-8b-2512 n=256: best d = 20 [d:tokens 4:83919 6:112847 8:94583 10:99662 12:111777 16:90601 20:79942] |
| T5 | FAIL | 11 | tokens to 10% on rand:n:d is lowest at d in 4..=10 | llm:mistralai/ministral-8b-2512 n=512: best d = 18 [d:tokens 4:157292 6:225647 8:174786 10:299055 12:298383 14:165054 16:226866 18:147815 20:159895 24:184160 28:208207] |

