package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol3698")]
   public dynamic class cursor_mc extends MovieClip
   {
      
      public var disable:MovieClip;
      
      public function cursor_mc()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

