package Game.Interface
{
   import flash.display.MovieClip;
   
   public class PreloaderWarning extends MovieClip
   {
      
      private var mGF:*;
      
      private var dispCont:*;
      
      public function PreloaderWarning()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         trace("init warning  ... ok !");
      }
   }
}

