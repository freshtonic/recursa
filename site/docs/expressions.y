%token INTEGER NAME
%left '+'
%left '*'
%right '^'
%right UMINUS
%left '!'
%%
expr: INTEGER                 { $$ = integer($1); }
    | NAME                    { $$ = name($1); }
    | '-' expr %prec UMINUS   { $$ = negate($2); }
    | expr '!'                { $$ = factorial($1); }
    | expr '^' expr           { $$ = power($1, $3); }
    | expr '*' expr           { $$ = multiply($1, $3); }
    | expr '+' expr           { $$ = add($1, $3); }
    | '(' expr ')'            { $$ = $2; }
    ;
