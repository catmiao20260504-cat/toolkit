#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "encoding.h"
#include "mem.h"
static void out(const void *p,size_t n){uint32_t l=n;fwrite(&l,4,1,stdout);if(n)fwrite(p,1,n,stdout);}
int main(void){uint32_t n;
 while(fread(&n,4,1,stdin)==1){char *s=malloc(n?n:1);if(fread(s,1,n,stdin)!=n)return 1;
  for(int op=0;op<7;op++){WXBuffer b;WXBuffer_Init(&b,0);
   if(op==0)WXJSON_EscapeString(&b,s,n);
   if(op==1||op==2)WXML_EscapeAttribute(&b,s,n,op==2);
   if(op==3||op==4)WXML_EscapeContent(&b,s,n,op==4);
   if(op==5)WXURL_EscapeURI(&b,s,n);
   if(op==6){char*u=WXURL_UnescapeURI(s,n);size_t k=0; /* compare up to first NUL */ k=strlen(u);out(u,k);WXFree(u);}
   else out(b.buffer,b.length);
   WXBuffer_Destroy(&b);}
  free(s);}
 return 0;}
