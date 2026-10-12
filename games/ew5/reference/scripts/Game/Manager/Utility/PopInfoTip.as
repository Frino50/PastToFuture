package Game.Manager.Utility
{
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.text.TextField;
   
   public class PopInfoTip extends MovieClip
   {
      
      public var cost:TextField;
      
      public var title:TextField;
      
      public var info:TextField;
      
      private var mGF:* = null;
      
      private var dispCont:* = null;
      
      private var clipSource:*;
      
      private var delayPop:int = 0;
      
      private var screenMinX:int = 0;
      
      private var screenMaxX:int = 700;
      
      private var screenMinY:int = 0;
      
      private var screenMaxY:int = 525;
      
      private var distanceClip:int = 10;
      
      private var textTitle:String = "";
      
      private var textCost:String = "";
      
      private var textInfo:String = "";
      
      public function PopInfoTip()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.clipSource.removeEventListener(MouseEvent.MOUSE_OUT,this.eventOut);
         this.clipSource = null;
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
      }
      
      public function init(param1:*, param2:*, param3:int = 0, param4:String = "", param5:String = "", param6:String = "", param7:int = 0, param8:int = 700, param9:int = 0, param10:int = 470) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU2;
         this.clipSource = param2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.visible = false;
         this.delayPop = param3;
         this.setTextValue(0,param4);
         this.setTextValue(1,param5);
         this.setTextValue(2,param6);
         this.setBorderLimit(param7,param8,param9,param10);
         this.update();
         this.clipSource.addEventListener(MouseEvent.MOUSE_OUT,this.eventOut,false,0,true);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      public function setBorderLimit(param1:int = 0, param2:int = 700, param3:int = 0, param4:int = 525) : *
      {
         this.screenMinX = param1;
         this.screenMaxX = param2;
         this.screenMinY = param3;
         this.screenMaxY = param4;
      }
      
      public function setTextValue(param1:int = 0, param2:String = "") : *
      {
         if(param1 == 0)
         {
            this.textTitle = param2;
         }
         else if(param1 == 1)
         {
            this.textCost = param2;
         }
         else if(param1 == 2)
         {
            this.textInfo = param2;
         }
      }
      
      private function update() : *
      {
         if(this.clipSource)
         {
            this.x = this.clipSource.x - Math.round(this.width / 2);
            if(this.x + Math.round(this.width) > this.screenMaxX)
            {
               this.x = this.screenMaxX - Math.round(this.width) - this.distanceClip;
            }
            else if(this.x < this.screenMinX)
            {
               this.x = this.screenMinX + this.distanceClip;
            }
            this.y = this.clipSource.y - Math.round(this.height) - this.distanceClip;
            if(this.y + Math.round(this.height) > this.screenMaxY)
            {
               this.y = this.screenMaxY - Math.round(this.height) - this.distanceClip;
            }
            else if(this.y < this.screenMinY)
            {
               this.y = this.clipSource.y + Math.round(this.clipSource.height) + this.distanceClip;
            }
         }
         this.title.htmlText = this.textTitle;
         this.cost.htmlText = this.textCost;
         this.info.htmlText = this.textInfo;
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.delayPop <= 0)
         {
            this.visible = true;
            this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         }
         else
         {
            this.delayPop = Math.max(this.delayPop - 1,0);
         }
      }
      
      private function eventOut(param1:MouseEvent) : void
      {
         this.destroy();
      }
   }
}

