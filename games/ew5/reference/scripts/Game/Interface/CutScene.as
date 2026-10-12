package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   
   public class CutScene extends MovieClip
   {
      
      public var btn_close:SimpleButton;
      
      public var btn_next:SimpleButton;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      public function CutScene()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.btn_next.addEventListener(MouseEvent.CLICK,this.nextClick,false,0,true);
         this.btn_close.addEventListener(MouseEvent.CLICK,this.closeClick,false,0,true);
         this.gotoAndPlay(1);
         trace("init cutscene ... ok !");
      }
      
      public function destroy() : *
      {
         this.btn_close.removeEventListener(MouseEvent.CLICK,this.closeClick);
         this.btn_next.removeEventListener(MouseEvent.CLICK,this.nextClick);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy cutscene ... ok !");
      }
      
      private function nextClick(param1:MouseEvent) : void
      {
         if(this.currentFrame == this.totalFrames)
         {
            this.destroy();
         }
         else
         {
            this.gotoAndPlay(this.currentFrame + 1);
         }
      }
      
      private function closeClick(param1:MouseEvent) : void
      {
         this.destroy();
      }
   }
}

